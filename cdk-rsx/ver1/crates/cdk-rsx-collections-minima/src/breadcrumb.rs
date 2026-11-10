//! Breadcrumb Filter: unary mini-filters, prefix eviction and CRUMB overflow.
//!
//! Independent scalar implementation of Krapivin et al., *Breadcrumb Filters:
//! Fast Fully Featured Filters*, §§3–4, <https://doi.org/10.1145/3786629>.
//! The power-of-two C=2 construction is used: every primary bucket has two
//! reversible overflow destinations, and each overflow tag carries a two-bit
//! breadcrumb. It is not cuckoo hashing and does not relocate overflow entries.
//! Mini-filter unary metadata replaces SIMD-specific implementation machinery.
//!
//! Counts refer to the stored fingerprint multiset: colliding exact keys share
//! their reported count. Insert/remove transitions require an authoritative
//! exact multiset. A positive result never authorizes deletion. Backend mutation
//! errors trap, relying on IC rollback; Full is checked before any mutation.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("breadcrumb.rs");

use crate::hash::{XXH64_POLICY, hash_key};
use crate::{Collection, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

pub const BREADCRUMB_POLICY: [u8; 32] = crate::contract(
    "MinimaBreadcrumbC2Unary/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);
pub const BREADCRUMB_PRIMARY_CAPACITY: usize = 48;
pub const BREADCRUMB_OVERFLOW_CAPACITY: usize = 24;
pub const BREADCRUMB_MINI_BUCKETS: usize = 16;
pub const BREADCRUMB_MAX_SCAN_BUCKETS: u32 = 256;
const BUCKET_BYTES: usize = 64;
const _: () = assert!(NODE_BYTES.is_multiple_of(BUCKET_BYTES));
const _: () = assert!(BREADCRUMB_PRIMARY_CAPACITY + BREADCRUMB_MINI_BUCKETS == 64);

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BreadcrumbConfig {
    /// Power of two in 4..=2^20. Overflow has half this many buckets.
    pub primary_buckets: u32,
    pub seed: u64,
}
// SAFETY: inline immutable interpretation configuration.
unsafe impl NyxusData for BreadcrumbConfig {
    const __NYXUS_POLICY: [u8; 32] = BREADCRUMB_POLICY;
}
impl BreadcrumbConfig {
    pub const fn contract(self) -> [u8; 32] {
        crate::contract(
            "MinimaBreadcrumbConfiguration/v1",
            &[],
            &[
                BREADCRUMB_POLICY,
                crate::width_contract("primary", self.primary_buckets as usize, &[]),
                crate::width_contract("seed", self.seed as usize, &[]),
            ],
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum BreadcrumbInsert {
    Inserted,
    Full,
}

/// Enumerable partial-hash identity, not an original key or ownership token.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BreadcrumbFingerprint {
    pub primary_bucket: u32,
    pub mini_bucket: u8,
    pub remainder: u8,
}

#[repr(C)]
pub struct BreadcrumbFilter<K: FixedKey> {
    nodes: Collection,
    config: BreadcrumbConfig,
    len: u64,
    key: PhantomData<K>,
}
// SAFETY: Collection owns admitted retained backing; only scalars and a ZST
// marker accompany it. Bucket arrays and workspace never become persistent.
unsafe impl<K: FixedKey> NyxusData for BreadcrumbFilter<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
struct Entry {
    mini: u8,
    tag: u16,
}
#[derive(Clone, Copy)]
struct Bucket {
    entries: [Entry; BREADCRUMB_PRIMARY_CAPACITY],
    len: usize,
}
impl Bucket {
    fn empty() -> Self {
        Self {
            entries: [Entry::default(); BREADCRUMB_PRIMARY_CAPACITY],
            len: 0,
        }
    }
    fn find(&self, entry: Entry) -> Option<usize> {
        self.entries[..self.len].iter().position(|e| *e == entry)
    }
    fn insert(&mut self, entry: Entry) {
        assert!(self.len < self.entries.len());
        let at = self.entries[..self.len].partition_point(|e| *e <= entry);
        self.entries.copy_within(at..self.len, at + 1);
        self.entries[at] = entry;
        self.len += 1;
    }
    fn remove(&mut self, at: usize) -> Entry {
        let out = self.entries[at];
        self.entries.copy_within(at + 1..self.len, at);
        self.len -= 1;
        self.entries[self.len] = Entry::default();
        out
    }
    fn minimum_crumb(&self, crumb: u16) -> Option<usize> {
        self.entries[..self.len]
            .iter()
            .position(|entry| entry.tag >> 8 == crumb)
    }
}

impl<K: FixedKey> BreadcrumbFilter<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaBreadcrumbKey/v1",
        &[],
        &[BREADCRUMB_POLICY, K::CONTRACT],
    );

    pub fn new(storage: &mut dyn Storage, config: BreadcrumbConfig) -> Result<Self> {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "Breadcrumb key exceeds workspace");
        }
        if !config.primary_buckets.is_power_of_two()
            || !(4..=1 << 20).contains(&config.primary_buckets)
        {
            return Err(Error::InvalidInput("Breadcrumb power-of-two geometry"));
        }
        Ok(Self {
            nodes: Collection::new(storage)?,
            config,
            len: 0,
            key: PhantomData,
        })
    }
    pub fn len(&self) -> u64 {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn config(&self) -> BreadcrumbConfig {
        self.config
    }
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }
    pub fn capacity(&self) -> u64 {
        u64::from(self.config.primary_buckets) * BREADCRUMB_PRIMARY_CAPACITY as u64
            + u64::from(self.config.primary_buckets / 2) * BREADCRUMB_OVERFLOW_CAPACITY as u64
    }
    pub fn payload_bytes(&self) -> u64 {
        self.overflow_at()
            + (u64::from(self.config.primary_buckets / 2) * BUCKET_BYTES as u64)
                .div_ceil(NODE_BYTES as u64)
                * NODE_BYTES as u64
    }

    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        self.nodes.validate(storage)?;
        if self.is_empty() {
            return Ok(false);
        }
        let fingerprint = self.fingerprint(key, workspace);
        let entry = Entry {
            mini: fingerprint.mini_bucket,
            tag: u16::from(fingerprint.remainder),
        };
        let primary =
            self.probe_bucket(storage, false, fingerprint.primary_bucket, entry, workspace)?;
        if primary.count != 0 {
            return Ok(true);
        }
        if primary.len != BREADCRUMB_PRIMARY_CAPACITY || entry < primary.last {
            return Ok(false);
        }
        for (bucket, crumb) in self.destinations(fingerprint.primary_bucket) {
            let overflow = self.probe_bucket(
                storage,
                true,
                bucket,
                Entry {
                    tag: entry.tag | crumb << 8,
                    ..entry
                },
                workspace,
            )?;
            if overflow.count != 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Fingerprint occurrence count, potentially overestimating an exact key's
    /// count. Both tiers are counted, including when the primary already matches.
    pub fn count(&self, storage: &dyn Storage, key: &K, workspace: &mut Workspace) -> Result<u64> {
        self.nodes.validate(storage)?;
        if self.is_empty() {
            return Ok(0);
        }
        let fingerprint = self.fingerprint(key, workspace);
        let entry = Entry {
            mini: fingerprint.mini_bucket,
            tag: u16::from(fingerprint.remainder),
        };
        let primary =
            self.probe_bucket(storage, false, fingerprint.primary_bucket, entry, workspace)?;
        let mut count = primary.count;
        if primary.len == BREADCRUMB_PRIMARY_CAPACITY && entry >= primary.last {
            for (bucket, crumb) in self.destinations(fingerprint.primary_bucket) {
                count += self
                    .probe_bucket(
                        storage,
                        true,
                        bucket,
                        Entry {
                            tag: entry.tag | crumb << 8,
                            ..entry
                        },
                        workspace,
                    )?
                    .count;
            }
        }
        Ok(count)
    }

    pub fn try_insert(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<BreadcrumbInsert> {
        self.nodes.validate(storage)?;
        let fingerprint = self.fingerprint(key, workspace);
        let entry = Entry {
            mini: fingerprint.mini_bucket,
            tag: u16::from(fingerprint.remainder),
        };
        let mut primary =
            self.read_bucket(storage, false, fingerprint.primary_bucket, workspace)?;
        if primary.len < BREADCRUMB_PRIMARY_CAPACITY {
            primary.insert(entry);
            self.allocate(storage);
            self.write_bucket(storage, false, fingerprint.primary_bucket, &primary);
        } else {
            // Stage the prefix eviction before touching payload bytes.
            let primary_changed = entry < primary.entries[primary.len - 1];
            let overflow_entry = if !primary_changed {
                entry
            } else {
                let at = primary.len - 1;
                let overflow = primary.remove(at);
                primary.insert(entry);
                overflow
            };
            let destinations = self.destinations(fingerprint.primary_bucket);
            let mut candidates = [
                self.read_bucket(storage, true, destinations[0].0, workspace)?,
                self.read_bucket(storage, true, destinations[1].0, workspace)?,
            ];
            if candidates
                .iter()
                .all(|b| b.len == BREADCRUMB_OVERFLOW_CAPACITY)
            {
                return Ok(BreadcrumbInsert::Full);
            }
            let choice = usize::from(candidates[0].len >= candidates[1].len);
            candidates[choice].insert(Entry {
                tag: overflow_entry.tag | destinations[choice].1 << 8,
                ..overflow_entry
            });
            self.allocate(storage);
            if primary_changed {
                self.write_bucket(storage, false, fingerprint.primary_bucket, &primary);
            }
            self.write_bucket(storage, true, destinations[choice].0, &candidates[choice]);
        }
        self.len += 1;
        Ok(BreadcrumbInsert::Inserted)
    }

    /// Remove one previously admitted occurrence. The caller must authorize
    /// exact presence; deleting from a filter positive alone is unsound.
    pub fn remove_known_present(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        self.nodes.validate(storage)?;
        if self.is_empty() {
            return Ok(false);
        }
        let fingerprint = self.fingerprint(key, workspace);
        let entry = Entry {
            mini: fingerprint.mini_bucket,
            tag: u16::from(fingerprint.remainder),
        };
        let mut primary =
            self.read_bucket(storage, false, fingerprint.primary_bucket, workspace)?;
        let found = primary.find(entry);
        if primary.len < BREADCRUMB_PRIMARY_CAPACITY {
            let Some(at) = found else {
                return Ok(false);
            };
            primary.remove(at);
            self.write_bucket(storage, false, fingerprint.primary_bucket, &primary);
        } else {
            let destinations = self.destinations(fingerprint.primary_bucket);
            let mut candidates = [
                self.read_bucket(storage, true, destinations[0].0, workspace)?,
                self.read_bucket(storage, true, destinations[1].0, workspace)?,
            ];
            if let Some(at) = found {
                primary.remove(at);
                let minima = [
                    candidates[0].minimum_crumb(destinations[0].1),
                    candidates[1].minimum_crumb(destinations[1].1),
                ];
                let choice = match minima {
                    [None, None] => None,
                    [Some(_), None] => Some(0),
                    [None, Some(_)] => Some(1),
                    [Some(a), Some(b)] => {
                        let a = candidates[0].entries[a];
                        let b = candidates[1].entries[b];
                        Some(usize::from((a.mini, a.tag & 255) >= (b.mini, b.tag & 255)))
                    }
                };
                if let Some(choice) = choice {
                    let promoted = candidates[choice].remove(minima[choice].unwrap());
                    primary.insert(Entry {
                        tag: promoted.tag & 255,
                        ..promoted
                    });
                    self.write_bucket(storage, true, destinations[choice].0, &candidates[choice]);
                }
                self.write_bucket(storage, false, fingerprint.primary_bucket, &primary);
            } else {
                let mut found = None;
                for choice in 0..2 {
                    if let Some(at) = candidates[choice].find(Entry {
                        tag: entry.tag | destinations[choice].1 << 8,
                        ..entry
                    }) {
                        found = Some((choice, at));
                        break;
                    }
                }
                let Some((choice, at)) = found else {
                    return Ok(false);
                };
                candidates[choice].remove(at);
                self.write_bucket(storage, true, destinations[choice].0, &candidates[choice]);
            }
        }
        self.len -= 1;
        Ok(true)
    }

    /// Visit an explicitly bounded number of physical mini-filters. Returns the
    /// next bucket cursor, or None at the end. Enumeration preserves occurrence
    /// multiplicity and reconstructs exactly the original partial-hash identity.
    pub fn scan_fingerprints(
        &self,
        storage: &dyn Storage,
        first_bucket: u32,
        bucket_limit: u32,
        mut visit: impl FnMut(BreadcrumbFingerprint),
        workspace: &mut Workspace,
    ) -> Result<Option<u32>> {
        self.nodes.validate(storage)?;
        if bucket_limit == 0 || bucket_limit > BREADCRUMB_MAX_SCAN_BUCKETS {
            return Err(Error::InvalidInput("Breadcrumb scan bound"));
        }
        let total = self.config.primary_buckets + self.config.primary_buckets / 2;
        if first_bucket > total {
            return Err(Error::Bounds);
        }
        if self.is_empty() {
            return Ok(None);
        }
        let end = first_bucket.saturating_add(bucket_limit).min(total);
        let mut index = first_bucket;
        while index < end {
            let overflow = index >= self.config.primary_buckets;
            let bucket_index = if overflow {
                index - self.config.primary_buckets
            } else {
                index
            };
            let at = if overflow { self.overflow_at() } else { 0 }
                + u64::from(bucket_index) * BUCKET_BYTES as u64;
            let tier_end = if overflow {
                end
            } else {
                end.min(self.config.primary_buckets)
            };
            let count = (tier_end - index)
                .min(((NODE_BYTES as u64 - at % NODE_BYTES as u64) / BUCKET_BYTES as u64) as u32);
            let bytes = &mut workspace.bytes_mut()[..count as usize * BUCKET_BYTES];
            self.nodes.read_at(storage, at, bytes)?;
            for (offset, encoded) in bytes.chunks_exact(BUCKET_BYTES).enumerate() {
                let bucket = decode_bucket(encoded, overflow)?;
                let bucket_index = bucket_index + offset as u32;
                for entry in &bucket.entries[..bucket.len] {
                    let primary_bucket = if overflow {
                        self.invert(bucket_index, entry.tag >> 8)?
                    } else {
                        bucket_index
                    };
                    visit(BreadcrumbFingerprint {
                        primary_bucket,
                        mini_bucket: entry.mini,
                        remainder: entry.tag as u8,
                    });
                }
            }
            index += count;
        }
        Ok((end < total).then_some(end))
    }
    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }

    fn fingerprint(&self, key: &K, workspace: &mut Workspace) -> BreadcrumbFingerprint {
        let hash = hash_key(key, self.config.seed, workspace);
        BreadcrumbFingerprint {
            primary_bucket: (hash >> 12) as u32 & (self.config.primary_buckets - 1),
            mini_bucket: (hash >> 8) as u8 & 15,
            remainder: hash as u8,
        }
    }
    fn destinations(&self, primary: u32) -> [(u32, u16); 2] {
        let overflow = self.config.primary_buckets / 2;
        [
            (primary / 2, (primary % 2) as u16),
            (
                primary / 4 + (primary % 2) * (overflow / 2),
                2 + ((primary / 2) % 2) as u16,
            ),
        ]
    }
    fn invert(&self, bucket: u32, crumb: u16) -> Result<u32> {
        let primary = match crumb {
            0..=1 => bucket * 2 + u32::from(crumb),
            2..=3 => {
                let half = self.config.primary_buckets / 4;
                let low = bucket / half;
                let high = bucket % half;
                high * 4 + u32::from(crumb - 2) * 2 + low
            }
            _ => return Err(Error::InvalidInput("Breadcrumb crumb invariant")),
        };
        if primary >= self.config.primary_buckets {
            return Err(Error::InvalidInput("Breadcrumb origin invariant"));
        }
        Ok(primary)
    }
    fn overflow_at(&self) -> u64 {
        (u64::from(self.config.primary_buckets) * BUCKET_BYTES as u64).div_ceil(NODE_BYTES as u64)
            * NODE_BYTES as u64
    }
    fn allocate(&mut self, storage: &mut dyn Storage) {
        self.nodes
            .ensure_nodes(storage, self.payload_bytes() / NODE_BYTES as u64)
            .expect("admitted Breadcrumb allocation failed");
    }
    fn read_bucket(
        &self,
        storage: &dyn Storage,
        overflow: bool,
        index: u32,
        workspace: &mut Workspace,
    ) -> Result<Bucket> {
        if self.nodes.block_count() == 0 {
            return Ok(Bucket::empty());
        }
        let at =
            if overflow { self.overflow_at() } else { 0 } + u64::from(index) * BUCKET_BYTES as u64;
        let bytes = &mut workspace.bytes_mut()[..BUCKET_BYTES];
        self.nodes.read_at(storage, at, bytes)?;
        decode_bucket(bytes, overflow)
    }
    fn probe_bucket(
        &self,
        storage: &dyn Storage,
        overflow: bool,
        index: u32,
        entry: Entry,
        workspace: &mut Workspace,
    ) -> Result<BucketProbe> {
        let at =
            if overflow { self.overflow_at() } else { 0 } + u64::from(index) * BUCKET_BYTES as u64;
        let bytes = &mut workspace.bytes_mut()[..BUCKET_BYTES];
        self.nodes.read_at(storage, at, bytes)?;
        probe_bucket(bytes, overflow, entry)
    }
    fn write_bucket(&self, storage: &mut dyn Storage, overflow: bool, index: u32, bucket: &Bucket) {
        let at =
            if overflow { self.overflow_at() } else { 0 } + u64::from(index) * BUCKET_BYTES as u64;
        self.nodes
            .write_at(storage, at, &encode_bucket(bucket, overflow))
            .expect("admitted Breadcrumb write failed");
    }
}

struct BucketProbe {
    len: usize,
    last: Entry,
    count: u64,
}

/// Select unary delimiters to find one mini-bucket, then search its encoded
/// sorted tags directly. Querying never materializes the other 15 mini-buckets.
fn probe_bucket(bytes: &[u8], overflow: bool, entry: Entry) -> Result<BucketProbe> {
    let metadata = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let len = metadata.count_ones() as usize;
    let capacity = if overflow {
        BREADCRUMB_OVERFLOW_CAPACITY
    } else {
        BREADCRUMB_PRIMARY_CAPACITY
    };
    if len > capacity {
        return Err(Error::InvalidInput("Breadcrumb bucket capacity invariant"));
    }
    // All entries must precede the sixteenth delimiter. The last used bit is
    // that zero; the remaining bits are padding, including at full capacity.
    if metadata >> (len + BREADCRUMB_MINI_BUCKETS - 1) != 0 {
        return Err(Error::InvalidInput("Breadcrumb unary invariant"));
    }
    let width = if overflow { 2 } else { 1 };
    let tag = |at: usize| {
        let at = 8 + at * width;
        if overflow {
            u16::from_le_bytes([bytes[at], bytes[at + 1]])
        } else {
            u16::from(bytes[at])
        }
    };
    let last = if len == 0 {
        Entry::default()
    } else {
        let tag = tag(len - 1);
        if overflow && tag >= 1024 {
            return Err(Error::InvalidInput("Breadcrumb tag invariant"));
        }
        Entry {
            mini: (64 - metadata.leading_zeros() as usize - len) as u8,
            tag,
        }
    };
    let mut delimiters = !metadata;
    let mut start = 0;
    let mut end = 0;
    for mini in 0..=entry.mini {
        end = delimiters.trailing_zeros() as usize - mini as usize;
        if mini == entry.mini {
            break;
        }
        start = end;
        delimiters &= delimiters - 1;
    }
    let bound = |upper: bool| {
        let (mut low, mut high) = (start, end);
        while low < high {
            let mid = low + (high - low) / 2;
            let value = tag(mid);
            if value < entry.tag || (upper && value == entry.tag) {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        low
    };
    Ok(BucketProbe {
        len,
        last,
        count: (bound(true) - bound(false)) as u64,
    })
}

fn decode_bucket(bytes: &[u8], overflow: bool) -> Result<Bucket> {
    let metadata = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let capacity = if overflow {
        BREADCRUMB_OVERFLOW_CAPACITY
    } else {
        BREADCRUMB_PRIMARY_CAPACITY
    };
    let width = if overflow { 2 } else { 1 };
    let mut bucket = Bucket::empty();
    let mut bit = 0;
    for mini in 0..BREADCRUMB_MINI_BUCKETS {
        while bit < 64 && metadata >> bit & 1 != 0 {
            if bucket.len == capacity {
                return Err(Error::InvalidInput("Breadcrumb bucket capacity invariant"));
            }
            let at = 8 + bucket.len * width;
            let tag = if overflow {
                u16::from_le_bytes([bytes[at], bytes[at + 1]])
            } else {
                u16::from(bytes[at])
            };
            if tag >= if overflow { 1024 } else { 256 } {
                return Err(Error::InvalidInput("Breadcrumb tag invariant"));
            }
            bucket.entries[bucket.len] = Entry {
                mini: mini as u8,
                tag,
            };
            bucket.len += 1;
            bit += 1;
        }
        if bit >= 64 {
            return Err(Error::InvalidInput("Breadcrumb unary invariant"));
        }
        bit += 1;
    }
    if (bit < 64 && metadata >> bit != 0)
        || bucket.entries[..bucket.len].windows(2).any(|e| e[0] > e[1])
    {
        return Err(Error::InvalidInput("Breadcrumb ordering invariant"));
    }
    Ok(bucket)
}
fn encode_bucket(bucket: &Bucket, overflow: bool) -> [u8; BUCKET_BYTES] {
    let mut out = [0; BUCKET_BYTES];
    let mut metadata = 0u64;
    for (i, entry) in bucket.entries[..bucket.len].iter().enumerate() {
        metadata |= 1u64 << (i + entry.mini as usize);
        let at = 8 + i * if overflow { 2 } else { 1 };
        out[at] = entry.tag as u8;
        if overflow {
            out[at + 1] = (entry.tag >> 8) as u8;
        }
    }
    out[..8].copy_from_slice(&metadata.to_le_bytes());
    out
}

#[cfg(test)]
#[path = "breadcrumb_tests.rs"]
mod tests;
