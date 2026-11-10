//! A deletable approximate set over four-entry, eight-byte cuckoo buckets.
//!
//! This uses partial-key cuckoo hashing from [Fan et al., CoNEXT 2014](https://www.cs.cmu.edu/~dga/papers/cuckoo-conext2014.pdf):
//! only nonzero 16-bit fingerprints are stored. The alternate bucket is the
//! current bucket XOR a seeded hash of that fingerprint, masked to a power of
//! two. Thus either candidate recovers the other without storing full keys.
//!
//! The caller's exact set owns admission and deletion. Call `try_insert` once
//! per exact absent-to-present transition and `remove_known_present` once per
//! exact present-to-absent transition, synchronously with the exact index. A
//! positive query cannot establish presence or authorize either transition.
//! Colliding fingerprints are stored separately, never deduplicated. Violating
//! this contract can cause false negatives for other keys.
//!
//! Queries merge both bucket reads when they share a logical 4 KiB page. An
//! insertion probes at most 64 distinct buckets before any payload mutation;
//! only a successful relocation path is written. `Full` leaves every payload
//! byte and descriptor field unchanged and does not mean every slot is full.
//! Backend mutation failures use the provider's execution-abort contract, not
//! a local journal. All workspace loans are synchronous and must end before
//! `await`.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("cuckoo_filter.rs");

use crate::hash::{XXH64_POLICY, hash_key, xxh64_u16};
use crate::{Collection, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const BUCKET_BYTES: usize = 8;
const ENTRIES: usize = 4;
const BUCKETS_PER_NODE: u32 = (NODE_BYTES / BUCKET_BYTES) as u32;
const ALTERNATE_DOMAIN: u64 = 0x6375_636b_6f6f_0001;
const ROOT: u8 = u8::MAX;
/// Total distinct bucket probes allowed by one insertion, including its roots.
pub const MAX_BUCKET_PROBES: usize = 64;
const _: () = assert!(NODE_BYTES.is_multiple_of(BUCKET_BYTES));
const _: () = assert!(MAX_BUCKET_PROBES < ROOT as usize);
const VISITED_SLOTS: usize = MAX_BUCKET_PROBES * 2;
const _: () = assert!(VISITED_SLOTS.is_power_of_two());

/// Complete bucket, fingerprint, seeded hash and relocation interpretation.
pub const CUCKOO_FILTER_POLICY: [u8; 32] = crate::contract(
    "MinimaCuckooFourU16Xxh64/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

/// A failed bounded search preserves the complete filter unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum CuckooInsert {
    Inserted,
    Full,
}

/// Move-only retained control; its exclusive stable blocks contain no keys.
#[repr(C)]
pub struct CuckooFilter<K: FixedKey> {
    nodes: Collection,
    len: u64,
    seed: u64,
    buckets: u32,
    key: PhantomData<K>,
}

// SAFETY: Collection owns only admitted retained authority and block handles.
// Remaining fields are inline scalars and a zero-sized marker, never a K,
// transient allocation, workspace or callback. CONTRACT pins interpretation.
unsafe impl<K: FixedKey> NyxusData for CuckooFilter<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

#[derive(Clone, Copy)]
struct Probe {
    fingerprint: u16,
    first: u32,
    second: u32,
}

// Transient search-tree links, not before-images or a persistent undo log.
#[derive(Clone, Copy)]
struct Visit {
    bucket: u32,
    fingerprint: u16,
    parent: u8,
    parent_slot: u8,
}
impl Visit {
    const EMPTY: Self = Self {
        bucket: 0,
        fingerprint: 0,
        parent: ROOT,
        parent_slot: 0,
    };
    fn root(bucket: u32, fingerprint: u16) -> Self {
        Self {
            bucket,
            fingerprint,
            ..Self::EMPTY
        }
    }
}

// An exact, bounded transient index of queued buckets. Valid bucket indices
// are below 2^31, so u32::MAX is an impossible value. At most 64 of the 128
// slots are occupied; an insertion always reaches an empty slot.
struct VisitedBuckets([u32; VISITED_SLOTS]);
impl VisitedBuckets {
    fn new() -> Self {
        Self([u32::MAX; VISITED_SLOTS])
    }

    fn insert(&mut self, bucket: u32) -> bool {
        let mut at =
            (bucket.wrapping_mul(0x9e37_79b1) >> (32 - VISITED_SLOTS.trailing_zeros())) as usize;
        loop {
            let old = &mut self.0[at];
            if *old == bucket {
                return false;
            }
            if *old == u32::MAX {
                *old = bucket;
                return true;
            }
            at = (at + 1) & (VISITED_SLOTS - 1);
        }
    }
}

impl<K: FixedKey> CuckooFilter<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaCuckooFilterKey/v1",
        &[],
        &[CUCKOO_FILTER_POLICY, K::CONTRACT],
    );

    /// Select a nonzero power-of-two bucket count and a saved, explicit seed.
    /// Stable allocation is lazy and rounds the full payload up to exclusive
    /// 64 KiB blocks. No insertion grows or reseeds an existing filter.
    ///
    /// ```compile_fail
    /// use cdk_rsx_collections_minima::{Arena, FixedBytes};
    /// use cdk_rsx_collections_minima::cuckoo_filter::CuckooFilter;
    /// use cdk_rsx_platform::memory::VecMemory;
    /// let mut arena = Arena::format(VecMemory::new()).unwrap();
    /// let _ = CuckooFilter::<FixedBytes<4097>>::new(&mut arena, 16, 0);
    /// ```
    pub fn new(storage: &mut dyn Storage, buckets: u32, seed: u64) -> Result<Self> {
        const {
            assert!(
                K::WIDTH <= NODE_BYTES,
                "cuckoo key exceeds shared workspace"
            );
        }
        if !buckets.is_power_of_two() {
            return Err(Error::InvalidInput("cuckoo power-of-two bucket count"));
        }
        Ok(Self {
            nodes: Collection::new(storage)?,
            len: 0,
            seed,
            buckets,
            key: PhantomData,
        })
    }

    /// Successful insertions minus removals. Exact cardinality depends on the
    /// caller following the exact-set transition contract.
    pub fn len(&self) -> u64 {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn capacity(&self) -> u64 {
        u64::from(self.buckets) * ENTRIES as u64
    }
    pub fn bucket_count(&self) -> u32 {
        self.buckets
    }
    pub fn seed(&self) -> u64 {
        self.seed
    }
    pub fn payload_bytes(&self) -> u64 {
        u64::from(self.buckets) * BUCKET_BYTES as u64
    }
    /// Exclusive 64 KiB payload blocks, including final padding.
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }

    /// `false` is definitely absent. `true` requires an exact lookup and never
    /// authorizes deletion or skipping a distinct key's insertion.
    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if self.is_empty() {
            self.nodes.validate(storage)?;
            return Ok(false);
        }
        let probe = self.probe(key, workspace);
        Ok(self.find_entry(storage, probe, workspace)?.is_some())
    }

    /// Add one occurrence for a key known absent in the caller's exact set.
    /// A matching stored fingerprint is not treated as a duplicate. A bounded
    /// unsuccessful path search returns `Full` without allocating or writing.
    pub fn try_insert(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<CuckooInsert> {
        let len = self.len.checked_add(1).ok_or(Error::Overflow)?;
        let probe = self.probe(key, workspace);
        if self.is_empty() {
            self.nodes.validate(storage)?;
            self.nodes
                .ensure_nodes(storage, self.payload_bytes().div_ceil(NODE_BYTES as u64))
                .expect("admitted cuckoo payload allocation failed");
            self.write_entry(storage, probe.first, 0, probe.fingerprint);
            self.len = len;
            return Ok(CuckooInsert::Inserted);
        }

        if self.buckets <= BUCKETS_PER_NODE && self.len >= self.capacity() * 15 / 16 {
            // At high load a bounded search often revisits this same logical
            // source page. One read of the used prefix serves both roots and
            // the complete preflight; no payload changes until a path exists.
            if self.try_insert_in_node(storage, probe, workspace)? {
                self.len = len;
                return Ok(CuckooInsert::Inserted);
            }
            return Ok(CuckooInsert::Full);
        }

        let buckets = if self.len > self.capacity() / 2
            && probe.first / BUCKETS_PER_NODE == probe.second / BUCKETS_PER_NODE
        {
            self.read_candidates(storage, probe, workspace)?
        } else {
            // At low load the first bucket normally has a free slot. Copying
            // its eight bytes avoids fetching the whole gap to the alternate;
            // denser same-page roots retain their single bounding-span read.
            let first = self.read_bucket(storage, probe.first, workspace)?;
            if let Some(slot) = first.iter().position(|entry| *entry == 0) {
                self.write_entry(storage, probe.first, slot, probe.fingerprint);
                self.len = len;
                return Ok(CuckooInsert::Inserted);
            }
            let second = if probe.first == probe.second {
                first
            } else {
                self.read_bucket(storage, probe.second, workspace)?
            };
            [first, second]
        };
        let roots = usize::from(probe.first != probe.second) + 1;
        for root in 0..roots {
            if let Some(slot) = buckets[root].iter().position(|entry| *entry == 0) {
                self.write_entry(
                    storage,
                    [probe.first, probe.second][root],
                    slot,
                    probe.fingerprint,
                );
                self.len = len;
                return Ok(CuckooInsert::Inserted);
            }
        }

        if self.try_relocate_with(storage, probe, buckets, roots, |storage, bucket| {
            self.read_bucket(storage, bucket, workspace)
        })? {
            self.len = len;
            Ok(CuckooInsert::Inserted)
        } else {
            Ok(CuckooInsert::Full)
        }
    }

    /// Remove one fingerprint for an exact present-to-absent transition.
    ///
    /// The caller must establish presence in its exact index, including a
    /// preceding successful insertion in this filter and no preceding removal
    /// for that occurrence. A filter positive is insufficient: removing an
    /// absent key may remove another key's colliding fingerprint. `false`
    /// reports a missing fingerprint, not permission to alter the exact set.
    pub fn remove_known_present(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if self.is_empty() {
            self.nodes.validate(storage)?;
            return Ok(false);
        }
        let probe = self.probe(key, workspace);
        if let Some((bucket, slot)) = self.find_entry(storage, probe, workspace)? {
            self.write_entry(storage, bucket, slot, 0);
            self.len -= 1;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }

    fn probe(&self, key: &K, workspace: &mut Workspace) -> Probe {
        let hash = hash_key(key, self.seed, workspace);
        let fingerprint = (hash as u16).max(1);
        let first = (hash >> 32) as u32 & (self.buckets - 1);
        Probe {
            fingerprint,
            first,
            second: self.alternate(first, fingerprint),
        }
    }

    fn alternate(&self, bucket: u32, fingerprint: u16) -> u32 {
        let hash = xxh64_u16(fingerprint, self.seed ^ ALTERNATE_DOMAIN);
        bucket ^ (hash as u32 & (self.buckets - 1))
    }

    fn find_entry(
        &self,
        storage: &dyn Storage,
        probe: Probe,
        workspace: &mut Workspace,
    ) -> Result<Option<(u32, usize)>> {
        if probe.first / BUCKETS_PER_NODE != probe.second / BUCKETS_PER_NODE {
            for index in [probe.first, probe.second] {
                let bucket = self.read_bucket(storage, index, workspace)?;
                if let Some(slot) = bucket.iter().position(|entry| *entry == probe.fingerprint) {
                    return Ok(Some((index, slot)));
                }
            }
        } else {
            let buckets = self.read_candidates(storage, probe, workspace)?;
            for (bucket, index) in buckets.iter().zip([probe.first, probe.second]) {
                if let Some(slot) = bucket.iter().position(|entry| *entry == probe.fingerprint) {
                    return Ok(Some((index, slot)));
                }
            }
        }
        Ok(None)
    }

    fn read_candidates(
        &self,
        storage: &dyn Storage,
        probe: Probe,
        workspace: &mut Workspace,
    ) -> Result<[[u16; ENTRIES]; 2]> {
        if probe.first / BUCKETS_PER_NODE == probe.second / BUCKETS_PER_NODE {
            let low = probe.first.min(probe.second);
            let span = (probe.first.abs_diff(probe.second) as usize + 1) * BUCKET_BYTES;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.nodes
                .read_at(storage, u64::from(low) * BUCKET_BYTES as u64, bytes)?;
            let first = (probe.first - low) as usize * BUCKET_BYTES;
            let second = (probe.second - low) as usize * BUCKET_BYTES;
            Ok([
                decode_bucket(&bytes[first..]),
                decode_bucket(&bytes[second..]),
            ])
        } else {
            Ok([
                self.read_bucket(storage, probe.first, workspace)?,
                self.read_bucket(storage, probe.second, workspace)?,
            ])
        }
    }

    fn read_bucket(
        &self,
        storage: &dyn Storage,
        bucket: u32,
        workspace: &mut Workspace,
    ) -> Result<[u16; ENTRIES]> {
        let bytes = &mut workspace.bytes_mut()[..BUCKET_BYTES];
        self.nodes
            .read_at(storage, u64::from(bucket) * BUCKET_BYTES as u64, bytes)?;
        Ok(decode_bucket(bytes))
    }

    fn enqueue(
        &self,
        visits: &mut [Visit; MAX_BUCKET_PROBES],
        visited: &mut VisitedBuckets,
        queued: &mut usize,
        parent: usize,
        entries: [u16; ENTRIES],
    ) {
        for (slot, fingerprint) in entries.into_iter().enumerate() {
            if *queued == MAX_BUCKET_PROBES {
                return;
            }
            let bucket = self.alternate(visits[parent].bucket, fingerprint);
            if !visited.insert(bucket) {
                continue;
            }
            visits[*queued] = Visit {
                bucket,
                fingerprint,
                parent: parent as u8,
                parent_slot: slot as u8,
            };
            *queued += 1;
        }
    }

    fn try_insert_in_node(
        &self,
        storage: &mut dyn Storage,
        probe: Probe,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        let bytes = &mut workspace.bytes_mut()[..self.payload_bytes() as usize];
        self.nodes.read_at(storage, 0, bytes)?;
        let bucket_at = |bucket: u32| decode_bucket(&bytes[bucket as usize * BUCKET_BYTES..]);
        let buckets = [bucket_at(probe.first), bucket_at(probe.second)];
        let roots = usize::from(probe.first != probe.second) + 1;
        for root in 0..roots {
            if let Some(slot) = buckets[root].iter().position(|entry| *entry == 0) {
                self.write_entry(
                    storage,
                    [probe.first, probe.second][root],
                    slot,
                    probe.fingerprint,
                );
                return Ok(true);
            }
        }
        self.try_relocate_with(storage, probe, buckets, roots, |_, bucket| {
            Ok(bucket_at(bucket))
        })
    }

    // Keep the search arrays off the ordinary insertion path's stack frame.
    #[inline(never)]
    fn try_relocate_with(
        &self,
        storage: &mut dyn Storage,
        probe: Probe,
        buckets: [[u16; ENTRIES]; 2],
        roots: usize,
        mut read_bucket: impl FnMut(&dyn Storage, u32) -> Result<[u16; ENTRIES]>,
    ) -> Result<bool> {
        let mut visits = [Visit::EMPTY; MAX_BUCKET_PROBES];
        let mut visited = VisitedBuckets::new();
        visits[0] = Visit::root(probe.first, probe.fingerprint);
        visited.insert(probe.first);
        if roots == 2 {
            visits[1] = Visit::root(probe.second, probe.fingerprint);
            visited.insert(probe.second);
        }
        let mut queued = roots;
        for root in 0..roots {
            self.enqueue(&mut visits, &mut visited, &mut queued, root, buckets[root]);
        }
        let mut next = roots;
        while next < queued {
            let bucket = read_bucket(storage, visits[next].bucket)?;
            if let Some(slot) = bucket.iter().position(|entry| *entry == 0) {
                self.apply_path(storage, &visits, next, slot);
                return Ok(true);
            }
            self.enqueue(&mut visits, &mut visited, &mut queued, next, bucket);
            next += 1;
        }
        Ok(false)
    }

    fn apply_path(
        &self,
        storage: &mut dyn Storage,
        visits: &[Visit; MAX_BUCKET_PROBES],
        mut current: usize,
        mut slot: usize,
    ) {
        loop {
            let visit = visits[current];
            self.write_entry(storage, visit.bucket, slot, visit.fingerprint);
            if visit.parent == ROOT {
                return;
            }
            slot = visit.parent_slot as usize;
            current = visit.parent as usize;
        }
    }

    fn write_entry(&self, storage: &mut dyn Storage, bucket: u32, slot: usize, fingerprint: u16) {
        self.nodes
            .write_at(
                storage,
                u64::from(bucket) * BUCKET_BYTES as u64 + (slot * 2) as u64,
                &fingerprint.to_le_bytes(),
            )
            .expect("admitted cuckoo payload write failed");
    }
}

fn decode_bucket(bytes: &[u8]) -> [u16; ENTRIES] {
    core::array::from_fn(|slot| {
        let at = slot * 2;
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    })
}

#[cfg(test)]
#[path = "cuckoo_filter_tests.rs"]
mod tests;
