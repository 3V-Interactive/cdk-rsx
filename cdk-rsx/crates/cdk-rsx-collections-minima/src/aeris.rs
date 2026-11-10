//! Aeris adaptive range filter with bounded growing fingerprints.
//!
//! Independent implementation of Chesetti et al., *Aeris Filter: A Strongly
//! and Monotonically Adaptive Range Filter*, §§3.1–3.2,
//! <https://doi.org/10.1145/3786621>. Quotient runs contain prefix-free keepsakes
//! with lexicographically ordered extension bits and distinct sorted mementos.
//! The three occupied/keepsake-end/extension bits retain the paper's meaning;
//! extension+end marks the last keepsake in a quotient run. Fingerprints grow
//! first by one memento width and thereafter by a whole slot width.
//!
//! Capacity is fixed. The pinned long hash is 128 bits, so adaptation can reject
//! unchanged at its length/slot limit. This bounded implementation makes no
//! infinite-expansion or unbounded-adversary guarantee. Rank/select scans and
//! proposed-image updates are scalar; a caller supplies bounded authoritative
//! backing keys instead of this collection owning the paper's B-epsilon tree.
//!
//! Refinement is an explicit mutable operation after a backing-key-confirmed
//! false positive. Read-only queries never adapt. Invoke refinement in a
//! committed update: IC query writes are discarded. Insertions and deletions
//! must be coupled synchronously to the exact set; positives never authorize
//! deletion. Mutation faults trap and use IC rollback, without an undo log.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("aeris.rs");

use crate::hash::{XXH64_POLICY, xxh64};
use crate::memento::{MEMENTO_POLICY, RunMetadata, SlotReader, bitmask, check_range};
use crate::{Collection, Error, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use std::collections::{BTreeMap, BTreeSet};

const HASH_EXTENSION_DOMAIN: u64 = 0x6165_7269_735f_0001;
pub const AERIS_POLICY: [u8; 32] = crate::contract(
    "MinimaAerisGrowingKeepsakes/v1",
    &[],
    &[
        SOURCE_POLICY,
        crate::MINIMA_POLICY,
        XXH64_POLICY,
        MEMENTO_POLICY,
    ],
);
pub const AERIS_MAX_KEYS: u32 = 1 << 20;
pub const AERIS_MAX_QUOTIENT_BITS: u8 = 16;
pub const AERIS_MAX_SHIFT: u32 = 4096;
/// Bounded input/results, separate from the configured complete backing bound.
pub const AERIS_MAX_BATCH_KEYS: usize = 1024;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AerisConfig {
    pub quotient_bits: u8,
    pub remainder_bits: u8,
    /// Inclusive integer range length, in 1..=2^32.
    pub max_range_len: u64,
    pub max_keys: u32,
    pub max_shift_slots: u32,
    /// Maximum total fingerprint length, including the implicit quotient.
    pub max_fingerprint_bits: u8,
    pub seed: u64,
}
// SAFETY: entirely inline scalar interpretation configuration.
unsafe impl NyxusData for AerisConfig {
    const __NYXUS_POLICY: [u8; 32] = AERIS_POLICY;
}
impl AerisConfig {
    pub const fn contract(self) -> [u8; 32] {
        crate::contract(
            "MinimaAerisConfiguration/v1",
            &[],
            &[
                AERIS_POLICY,
                crate::width_contract("quotient", self.quotient_bits as usize, &[]),
                crate::width_contract("remainder", self.remainder_bits as usize, &[]),
                crate::width_contract("range", self.max_range_len as usize, &[]),
                crate::width_contract("keys", self.max_keys as usize, &[]),
                crate::width_contract("shift", self.max_shift_slots as usize, &[]),
                crate::width_contract("fingerprint-bound", self.max_fingerprint_bits as usize, &[]),
                crate::width_contract("seed", self.seed as usize, &[]),
            ],
        )
    }
    fn validate(self) -> Result<u8> {
        if !(1..=AERIS_MAX_QUOTIENT_BITS).contains(&self.quotient_bits)
            || !(1..=32).contains(&self.remainder_bits)
            || !(1..=1u64 << 32).contains(&self.max_range_len)
            || !(1..=AERIS_MAX_KEYS).contains(&self.max_keys)
            || !(1..=AERIS_MAX_SHIFT).contains(&self.max_shift_slots)
            || self.max_fingerprint_bits < self.quotient_bits + self.remainder_bits
            || self.max_fingerprint_bits > 128
        {
            return Err(Error::InvalidInput("Aeris configuration"));
        }
        // A one-bit memento also supports point-only instances and guarantees
        // a nonzero first extension quantum; no zero-width shift is performed.
        Ok(((u64::BITS - (self.max_range_len - 1).leading_zeros()) as u8).max(1))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum AerisInsert {
    Inserted,
    Full,
    FingerprintLimit,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum AerisRefinement {
    /// The query is empty-negative or has a real backing key in its range.
    NotFalsePositive,
    Refined,
    Full,
    FingerprintLimit,
}

/// Nonowning high-bit hash prefix. Value is right aligned to its bit length.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct AerisFingerprint {
    pub value: u128,
    pub bits: u8,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Keepsake {
    fingerprint: AerisFingerprint,
    mementos: Vec<u64>,
}

#[repr(C)]
pub struct AerisFilter {
    nodes: Collection,
    config: AerisConfig,
    len: u64,
    refinements: u64,
    used_slots: u32,
    memento_bits: u8,
}
// SAFETY: retained Collection authority and inline scalars only. Decoded
// fingerprints, backing-key lists and proposed images are bounded transients.
unsafe impl NyxusData for AerisFilter {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl AerisFilter {
    pub const CONTRACT: [u8; 32] = AERIS_POLICY;
    pub fn new(storage: &mut dyn Storage, config: AerisConfig) -> Result<Self> {
        let memento_bits = config.validate()?;
        Ok(Self {
            nodes: Collection::new(storage)?,
            config,
            len: 0,
            refinements: 0,
            used_slots: 0,
            memento_bits,
        })
    }
    pub fn len(&self) -> u64 {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn config(&self) -> AerisConfig {
        self.config
    }
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }
    pub fn encoded_slots(&self) -> u32 {
        self.used_slots
    }
    pub fn refinement_count(&self) -> u64 {
        self.refinements
    }
    pub fn memento_bits(&self) -> u8 {
        self.memento_bits
    }
    pub fn payload_bytes(&self) -> u64 {
        self.geometry().bytes()
    }

    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        self.may_contain_range(storage, key, key, workspace)
    }
    pub fn may_contain_range(
        &self,
        storage: &dyn Storage,
        lower: u64,
        upper: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        check_range(lower, upper, self.config.max_range_len)?;
        self.nodes.validate(storage)?;
        if self.is_empty() {
            return Ok(false);
        }
        let g = self.geometry();
        let first = lower >> self.memento_bits;
        let last = upper >> self.memento_bits;
        let mask = bitmask(self.memento_bits);
        for partition in first..=last {
            let hash = self.partition_hash(partition);
            let canonical = (hash >> (128 - self.config.quotient_bits)) as u32;
            let run = {
                let mut metadata = RunMetadata::new(&self.nodes, storage, g.slots, 3, workspace);
                let Some((start, end)) = metadata.locate(canonical, self.config.max_shift_slots)?
                else {
                    continue;
                };
                QueryRun::read(&mut metadata, start, end)?
            };
            let mut slots = SlotReader::new(
                &self.nodes,
                storage,
                workspace,
                g.data_at,
                run.start,
                run.end,
                g.width,
            );
            let low = if partition == first { lower & mask } else { 0 };
            let high = if partition == last {
                upper & mask
            } else {
                mask
            };
            if self.query_run(&mut slots, &run, canonical, hash, low, high)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Call exactly once per exact absent-to-present transition. Distinct
    /// colliding keys may share a memento; their multiplicity remains in the
    /// authoritative backing set and is consulted for safe removal/refinement.
    pub fn try_insert(
        &mut self,
        storage: &mut dyn Storage,
        key: u64,
        workspace: &mut Workspace,
    ) -> Result<AerisInsert> {
        self.nodes.validate(storage)?;
        if self.len >= u64::from(self.config.max_keys) {
            return Ok(AerisInsert::Full);
        }
        let mut boxes = self.read_boxes(storage, workspace)?;
        let hash = self.partition_hash(key >> self.memento_bits);
        let memento = key & bitmask(self.memento_bits);
        if let Some(at) = matching_box(&boxes, hash) {
            let b = &mut boxes[at];
            match b.mementos.binary_search(&memento) {
                Ok(_) => {
                    // A distinct exact key can share this complete stored
                    // identity. Only the retained admitted-key count changes.
                    self.len += 1;
                    return Ok(AerisInsert::Inserted);
                }
                Err(at) => b.mementos.insert(at, memento),
            }
        } else {
            let mut bits = self.initial_bits();
            while boxes
                .iter()
                .any(|b| overlaps(prefix(hash, bits), b.fingerprint))
            {
                let Some(next) = self.next_bits(bits) else {
                    return Ok(AerisInsert::FingerprintLimit);
                };
                bits = next;
            }
            boxes.push(Keepsake {
                fingerprint: prefix(hash, bits),
                mementos: vec![memento],
            });
        }
        self.sort_boxes(&mut boxes);
        let Some(image) = self.encode(&boxes)? else {
            return Ok(AerisInsert::Full);
        };
        self.publish(storage, &image, workspace);
        self.len += 1;
        self.used_slots = image.used;
        Ok(AerisInsert::Inserted)
    }

    /// `backing_keys` is the complete authoritative exact set BEFORE removal,
    /// including `key`, bounded by max_keys. It must describe this filter's
    /// admitted keys, not just filter positives or a sample. Remove from the
    /// exact set only after success, in the same synchronous committed update.
    pub fn remove_known_present(
        &mut self,
        storage: &mut dyn Storage,
        key: u64,
        backing_keys: &[u64],
        workspace: &mut Workspace,
    ) -> Result<bool> {
        let mut boxes = self.read_boxes(storage, workspace)?;
        self.validate_backing(&boxes, backing_keys)?;
        if !backing_keys.contains(&key) {
            return Ok(false);
        }
        let hash = self.partition_hash(key >> self.memento_bits);
        let at = matching_box(&boxes, hash).ok_or_else(corrupt)?;
        let memento = key & bitmask(self.memento_bits);
        let shared = backing_keys.iter().any(|other| {
            *other != key
                && *other & bitmask(self.memento_bits) == memento
                && matches(
                    boxes[at].fingerprint,
                    self.partition_hash(*other >> self.memento_bits),
                )
        });
        if !shared {
            let index = boxes[at]
                .mementos
                .binary_search(&memento)
                .map_err(|_| corrupt())?;
            boxes[at].mementos.remove(index);
            if boxes[at].mementos.is_empty() {
                boxes.remove(at);
            }
            let image = self
                .encode(&boxes)?
                .expect("Aeris deletion cannot exhaust capacity");
            self.publish(storage, &image, workspace);
            self.used_slots = image.used;
        }
        self.len -= 1;
        Ok(true)
    }

    /// Confirm a false positive against the complete authoritative backing set,
    /// then split all affected keepsakes using the paper's extension quanta.
    /// A capacity/hash bound returns unchanged, so the original positive remains
    /// valid. A successful refinement makes this query negative for this dataset.
    pub fn refine_false_positive(
        &mut self,
        storage: &mut dyn Storage,
        lower: u64,
        upper: u64,
        backing_keys: &[u64],
        workspace: &mut Workspace,
    ) -> Result<AerisRefinement> {
        check_range(lower, upper, self.config.max_range_len)?;
        let boxes = self.read_boxes(storage, workspace)?;
        self.validate_backing(&boxes, backing_keys)?;
        if backing_keys
            .iter()
            .any(|key| lower <= *key && *key <= upper)
            || !self.query_boxes(&boxes, lower, upper)
        {
            return Ok(AerisRefinement::NotFalsePositive);
        }
        let first = lower >> self.memento_bits;
        let last = upper >> self.memento_bits;
        let mask = bitmask(self.memento_bits);
        let mut proposed = Vec::new();
        for b in boxes {
            let affected = (first..=last).any(|partition| {
                let low = if partition == first { lower & mask } else { 0 };
                let high = if partition == last {
                    upper & mask
                } else {
                    mask
                };
                matches(b.fingerprint, self.partition_hash(partition))
                    && intersects(&b.mementos, low, high)
            });
            if !affected {
                proposed.push(b);
                continue;
            }
            let keys: Vec<_> = backing_keys
                .iter()
                .copied()
                .filter(|key| {
                    matches(
                        b.fingerprint,
                        self.partition_hash(*key >> self.memento_bits),
                    )
                })
                .collect();
            let mut bits = b.fingerprint.bits;
            loop {
                let collision = (first..=last).any(|partition| {
                    let low = if partition == first { lower & mask } else { 0 };
                    let high = if partition == last {
                        upper & mask
                    } else {
                        mask
                    };
                    let query = prefix(self.partition_hash(partition), bits);
                    keys.iter().any(|key| {
                        let memento = *key & mask;
                        low <= memento
                            && memento <= high
                            && prefix(self.partition_hash(*key >> self.memento_bits), bits) == query
                    })
                });
                if !collision {
                    break;
                }
                let Some(next) = self.next_bits(bits) else {
                    return Ok(AerisRefinement::FingerprintLimit);
                };
                bits = next;
            }
            // Every partition in the old keepsake is redistributed, including
            // the query's own partition when its real keys lie outside the range.
            let mut split: BTreeMap<u128, Vec<u64>> = BTreeMap::new();
            for key in keys {
                split
                    .entry(prefix(self.partition_hash(key >> self.memento_bits), bits).value)
                    .or_default()
                    .push(key & mask);
            }
            for (value, mut mementos) in split {
                mementos.sort_unstable();
                mementos.dedup();
                proposed.push(Keepsake {
                    fingerprint: AerisFingerprint { value, bits },
                    mementos,
                });
            }
        }
        self.sort_boxes(&mut proposed);
        let Some(image) = self.encode(&proposed)? else {
            return Ok(AerisRefinement::Full);
        };
        assert!(
            !self.query_boxes(&proposed, lower, upper),
            "Aeris refinement must resolve query"
        );
        self.publish(storage, &image, workspace);
        self.used_slots = image.used;
        self.refinements = self
            .refinements
            .checked_add(1)
            .expect("Aeris refinement count overflow");
        Ok(AerisRefinement::Refined)
    }
    /// Input-order exact-authorized insertions, with one source decode and at
    /// most one publication. Full/FingerprintLimit leave that attempted input
    /// unchanged. Every intermediate slot/load/displacement limit matches scalar
    /// insertion; a returned error leaves the published state unchanged.
    pub fn try_insert_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[u64],
        workspace: &mut Workspace,
    ) -> Result<Vec<AerisInsert>> {
        if keys.len() > AERIS_MAX_BATCH_KEYS {
            return Err(Error::Capacity);
        }
        self.nodes.validate(storage)?;
        let mut results = Vec::new();
        results
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        if keys.is_empty() || self.len >= u64::from(self.config.max_keys) {
            results.resize(keys.len(), AerisInsert::Full);
            return Ok(results);
        }
        if let [key] = keys {
            results.push(self.try_insert(storage, *key, workspace)?);
            return Ok(results);
        }
        let mut boxes = self.read_boxes(storage, workspace)?;
        let mut len = self.len;
        let mut dirty = false;
        for &key in keys {
            if len >= u64::from(self.config.max_keys) {
                results.push(AerisInsert::Full);
                continue;
            }
            let hash = self.partition_hash(key >> self.memento_bits);
            let memento = key & bitmask(self.memento_bits);
            let (fingerprint, inserted) = if let Some(at) = matching_box(&boxes, hash) {
                match boxes[at].mementos.binary_search(&memento) {
                    Ok(_) => {
                        len += 1;
                        results.push(AerisInsert::Inserted);
                        continue;
                    }
                    Err(m) => boxes[at].mementos.insert(m, memento),
                }
                (boxes[at].fingerprint, false)
            } else {
                let mut bits = self.initial_bits();
                while boxes
                    .iter()
                    .any(|b| overlaps(prefix(hash, bits), b.fingerprint))
                {
                    let Some(next) = self.next_bits(bits) else {
                        break;
                    };
                    bits = next;
                }
                if boxes
                    .iter()
                    .any(|b| overlaps(prefix(hash, bits), b.fingerprint))
                {
                    results.push(AerisInsert::FingerprintLimit);
                    continue;
                }
                let fingerprint = prefix(hash, bits);
                boxes.push(Keepsake {
                    fingerprint,
                    mementos: vec![memento],
                });
                (fingerprint, true)
            };
            self.sort_boxes(&mut boxes);
            if self.bulk_fits_boxes(&boxes) {
                len += 1;
                dirty = true;
                results.push(AerisInsert::Inserted);
            } else {
                let at = boxes
                    .iter()
                    .position(|b| b.fingerprint == fingerprint)
                    .unwrap();
                if inserted {
                    boxes.remove(at);
                } else {
                    let m = boxes[at].mementos.binary_search(&memento).unwrap();
                    boxes[at].mementos.remove(m);
                }
                results.push(AerisInsert::Full);
            }
        }
        if dirty {
            let image = self.encode(&boxes)?.expect("preflighted Aeris batch image");
            self.publish(storage, &image, workspace);
            self.used_slots = image.used;
        }
        self.len = len;
        Ok(results)
    }

    /// Remove in input order using the complete authoritative exact backing
    /// BEFORE this batch. Validate that backing once; retain a shared stored
    /// identity until its last remaining exact key is removed. Results match
    /// scalar calls with the backing updated after each successful removal.
    /// The caller commits its exact-set removals only after this succeeds.
    pub fn remove_known_present_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[u64],
        backing_keys: &[u64],
        workspace: &mut Workspace,
    ) -> Result<Vec<bool>> {
        if keys.len() > AERIS_MAX_BATCH_KEYS {
            return Err(Error::Capacity);
        }
        let mut results = Vec::new();
        results
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        if let [key] = keys {
            results.push(self.remove_known_present(storage, *key, backing_keys, workspace)?);
            return Ok(results);
        }
        let mut boxes = self.read_boxes(storage, workspace)?;
        self.validate_backing(&boxes, backing_keys)?;
        if keys.is_empty() {
            return Ok(results);
        }
        let mut remaining: BTreeSet<_> = backing_keys.iter().copied().collect();
        let mut counts = BTreeMap::<(AerisFingerprint, u64), usize>::new();
        for &key in backing_keys {
            let hash = self.partition_hash(key >> self.memento_bits);
            let b = &boxes[matching_box(&boxes, hash).ok_or_else(corrupt)?];
            *counts
                .entry((b.fingerprint, key & bitmask(self.memento_bits)))
                .or_default() += 1;
        }
        let mut removed = 0;
        let mut dirty = false;
        for &key in keys {
            if !remaining.remove(&key) {
                results.push(false);
                continue;
            }
            let hash = self.partition_hash(key >> self.memento_bits);
            let at = matching_box(&boxes, hash).ok_or_else(corrupt)?;
            let memento = key & bitmask(self.memento_bits);
            let count = counts
                .get_mut(&(boxes[at].fingerprint, memento))
                .ok_or_else(corrupt)?;
            *count -= 1;
            if *count == 0 {
                let m = boxes[at]
                    .mementos
                    .binary_search(&memento)
                    .map_err(|_| corrupt())?;
                boxes[at].mementos.remove(m);
                if boxes[at].mementos.is_empty() {
                    boxes.remove(at);
                }
                dirty = true;
            }
            removed += 1;
            results.push(true);
        }
        if dirty {
            let image = self.encode(&boxes)?.expect("Aeris batch deletion capacity");
            self.publish(storage, &image, workspace);
            self.used_slots = image.used;
        }
        self.len -= removed;
        Ok(results)
    }

    fn bulk_fits_boxes(&self, boxes: &[Keepsake]) -> bool {
        let g = self.geometry();
        let mut position = 0usize;
        let mut used = 0usize;
        for b in boxes {
            let canonical = self.canonical(b.fingerprint) as usize;
            position = position.max(canonical);
            let bits = self.config.remainder_bits as usize
                + (b.fingerprint.bits - self.initial_bits()) as usize
                + b.mementos.len() * self.memento_bits as usize;
            let count = bits.div_ceil(g.width as usize);
            let end = position + count;
            if b.mementos.is_empty()
                || end > g.slots as usize
                || end - 1 - canonical > self.config.max_shift_slots as usize
            {
                return false;
            }
            used += count;
            position = end;
        }
        used as u64 * 100 <= u64::from(g.canonical) * 95
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }

    fn initial_bits(&self) -> u8 {
        self.config.quotient_bits + self.config.remainder_bits
    }
    fn next_bits(&self, bits: u8) -> Option<u8> {
        let increment = if bits == self.initial_bits() {
            self.memento_bits
        } else {
            self.config.remainder_bits + self.memento_bits
        };
        bits.checked_add(increment)
            .filter(|next| *next <= self.config.max_fingerprint_bits)
    }
    fn partition_hash(&self, partition: u64) -> u128 {
        let bytes = partition.to_le_bytes();
        (u128::from(xxh64(&bytes, self.config.seed)) << 64)
            | u128::from(xxh64(&bytes, self.config.seed ^ HASH_EXTENSION_DOMAIN))
    }
    fn canonical(&self, fingerprint: AerisFingerprint) -> u32 {
        (fingerprint.value >> (fingerprint.bits - self.config.quotient_bits)) as u32
    }
    fn sort_boxes(&self, boxes: &mut [Keepsake]) {
        boxes.sort_by_key(|b| b.fingerprint.value << (128 - b.fingerprint.bits));
    }
    fn query_boxes(&self, boxes: &[Keepsake], lower: u64, upper: u64) -> bool {
        let first = lower >> self.memento_bits;
        let last = upper >> self.memento_bits;
        let mask = bitmask(self.memento_bits);
        (first..=last).any(|partition| {
            let hash = self.partition_hash(partition);
            let low = if partition == first { lower & mask } else { 0 };
            let high = if partition == last {
                upper & mask
            } else {
                mask
            };
            matching_box(boxes, hash).is_some_and(|at| intersects(&boxes[at].mementos, low, high))
        })
    }
    fn validate_backing(&self, boxes: &[Keepsake], keys: &[u64]) -> Result<()> {
        if keys.len() > self.config.max_keys as usize || keys.len() as u64 != self.len {
            return Err(Error::InvalidInput("Aeris complete backing-key bound"));
        }
        let mut sorted = keys.to_vec();
        sorted.sort_unstable();
        if sorted.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(Error::InvalidInput("Aeris exact-set duplicate"));
        }
        let mut expected = vec![Vec::new(); boxes.len()];
        for key in keys {
            let hash = self.partition_hash(*key >> self.memento_bits);
            let at = matching_box(boxes, hash).ok_or(Error::InvalidInput(
                "Aeris backing-key fingerprint mismatch",
            ))?;
            expected[at].push(*key & bitmask(self.memento_bits));
        }
        for (b, mut mementos) in boxes.iter().zip(expected) {
            mementos.sort_unstable();
            mementos.dedup();
            if mementos != b.mementos {
                return Err(Error::InvalidInput("Aeris backing-key memento mismatch"));
            }
        }
        Ok(())
    }
    fn geometry(&self) -> Geometry {
        Geometry::new(
            self.config.quotient_bits,
            self.config.max_shift_slots,
            self.config.remainder_bits + self.memento_bits,
        )
    }

    fn read_boxes(
        &self,
        storage: &dyn Storage,
        workspace: &mut Workspace,
    ) -> Result<Vec<Keepsake>> {
        self.nodes.validate(storage)?;
        if self.is_empty() {
            return Ok(Vec::new());
        }
        let g = self.geometry();
        // Keep metadata separate while the one borrowed workspace streams
        // payload nodes. Neither the padded image nor a second decoded slot
        // array needs to coexist with the complete keepsake result.
        let mut metadata = vec![0; g.metadata_bytes()];
        self.nodes.read_at(storage, 0, &mut metadata)?;
        let mut slots = SlotReader::new(
            &self.nodes,
            storage,
            workspace,
            g.data_at,
            0,
            g.slots - 1,
            g.width,
        );
        let mut out = Vec::new();
        let mut position = 0u32;
        let mut used = 0u32;
        let mut mementos = 0u64;
        for canonical in 0..g.canonical {
            if !flag(&metadata, canonical, 0) {
                continue;
            }
            position = position.max(canonical);
            loop {
                let end = (position..g.slots)
                    .find(|slot| flag(&metadata, *slot, 1))
                    .ok_or_else(corrupt)?;
                let b = self.decode_box(canonical, &mut slots, &metadata, position, end)?;
                mementos += b.mementos.len() as u64;
                if mementos > self.len || out.len() >= self.config.max_keys as usize {
                    return Err(corrupt());
                }
                out.push(b);
                used += end - position + 1;
                position = end + 1;
                if flag(&metadata, end, 2) {
                    break;
                }
                if position == g.slots {
                    return Err(corrupt());
                }
            }
        }
        if used != self.used_slots
            || out.windows(2).any(|pair| {
                overlaps(pair[0].fingerprint, pair[1].fingerprint)
                    || pair[0].fingerprint.value << (128 - pair[0].fingerprint.bits)
                        >= pair[1].fingerprint.value << (128 - pair[1].fingerprint.bits)
            })
        {
            return Err(corrupt());
        }
        Ok(out)
    }

    /// Decode only the selected quotient run. Extension/end bits are a bounded
    /// copy of that run's metadata; payload bytes stream through the caller's
    /// one workspace, without building a proposed image or decoded containers.
    fn query_run(
        &self,
        slots: &mut SlotReader<'_, '_>,
        run: &QueryRun,
        canonical: u32,
        hash: u128,
        low: u64,
        high: u64,
    ) -> Result<bool> {
        let f = self.config.remainder_bits;
        let m = self.memento_bits;
        let w = f + m;
        let mut position = run.start;
        let mut previous_fingerprint = None;
        let mut total = 0u64;
        let mut found = false;
        while position <= run.end {
            let end = run.box_end(position)?;
            let relative = position - run.start;
            let count = end - position + 1;
            let first = slots.slot(relative)?;
            let mut fingerprint = AerisFingerprint {
                value: (u128::from(canonical) << f) | u128::from(first & bitmask(f)),
                bits: self.initial_bits(),
            };
            let mut at = f as usize;
            if run.flag(position, 1) && !run.flag(position, 0) {
                fingerprint.value = (fingerprint.value << m) | u128::from(first >> f);
                fingerprint.bits = fingerprint.bits.checked_add(m).ok_or_else(corrupt)?;
                let mut slot = 1;
                while slot < count - 1
                    && run.flag(position + slot, 1)
                    && !run.flag(position + slot, 0)
                {
                    fingerprint.bits = fingerprint.bits.checked_add(w).ok_or_else(corrupt)?;
                    if fingerprint.bits > self.config.max_fingerprint_bits {
                        return Err(corrupt());
                    }
                    fingerprint.value =
                        (fingerprint.value << w) | u128::from(slots.slot(relative + slot)?);
                    slot += 1;
                }
                at = slot as usize * w as usize;
            }
            if fingerprint.bits > self.config.max_fingerprint_bits {
                return Err(corrupt());
            }
            if previous_fingerprint.is_some_and(|previous: AerisFingerprint| {
                overlaps(previous, fingerprint)
                    || previous.value << (128 - previous.bits)
                        >= fingerprint.value << (128 - fingerprint.bits)
            }) {
                return Err(corrupt());
            }
            previous_fingerprint = Some(fingerprint);
            let matching = matches(fingerprint, hash);
            let mut previous = None;
            let mut mementos = 0u64;
            while at + m as usize <= count as usize * w as usize {
                let memento = slots.bits(relative as usize * w as usize + at, m)?;
                // A nonincreasing value is the existing padding terminator.
                if previous.is_some_and(|old| old >= memento) {
                    break;
                }
                found |= matching && low <= memento && memento <= high;
                previous = Some(memento);
                mementos += 1;
                at += m as usize;
            }
            if mementos == 0 || mementos > u64::from(self.config.max_keys) {
                return Err(corrupt());
            }
            total += mementos;
            if total > self.len {
                return Err(corrupt());
            }
            position = end + 1;
        }
        Ok(found)
    }
    fn decode_box(
        &self,
        canonical: u32,
        slots: &mut SlotReader<'_, '_>,
        metadata: &[u8],
        start: u32,
        end: u32,
    ) -> Result<Keepsake> {
        let f = self.config.remainder_bits;
        let m = self.memento_bits;
        let w = f + m;
        let count = end - start + 1;
        let first = slots.slot(start)?;
        let mut fingerprint = AerisFingerprint {
            value: (u128::from(canonical) << f) | u128::from(first & bitmask(f)),
            bits: self.initial_bits(),
        };
        let mut at = f as usize;
        if flag(metadata, start, 2) && !flag(metadata, start, 1) {
            fingerprint.value = (fingerprint.value << m) | u128::from(first >> f);
            fingerprint.bits = fingerprint.bits.checked_add(m).ok_or_else(corrupt)?;
            let mut slot = 1;
            while slot < count - 1
                && flag(metadata, start + slot, 2)
                && !flag(metadata, start + slot, 1)
            {
                fingerprint.bits = fingerprint.bits.checked_add(w).ok_or_else(corrupt)?;
                if fingerprint.bits > self.config.max_fingerprint_bits {
                    return Err(corrupt());
                }
                fingerprint.value =
                    (fingerprint.value << w) | u128::from(slots.slot(start + slot)?);
                slot += 1;
            }
            at = slot as usize * w as usize;
        }
        if fingerprint.bits > self.config.max_fingerprint_bits {
            return Err(corrupt());
        }
        let mut mementos = Vec::new();
        while at + m as usize <= count as usize * w as usize {
            let memento = slots.bits(start as usize * w as usize + at, m)?;
            if mementos.last().is_some_and(|previous| *previous >= memento) {
                break;
            }
            mementos.push(memento);
            at += m as usize;
            if mementos.len() > self.config.max_keys as usize {
                return Err(corrupt());
            }
        }
        if mementos.is_empty() {
            return Err(corrupt());
        }
        Ok(Keepsake {
            fingerprint,
            mementos,
        })
    }

    fn encode(&self, boxes: &[Keepsake]) -> Result<Option<Image>> {
        let g = self.geometry();
        let mut image = Image {
            metadata: vec![0; g.metadata_bytes()],
            slots: vec![0; g.slots as usize],
            used: 0,
        };
        let mut position = 0usize;
        for (index, b) in boxes.iter().enumerate() {
            let canonical = self.canonical(b.fingerprint);
            position = position.max(canonical as usize);
            let extension = b.fingerprint.bits - self.initial_bits();
            let prefix_bits = self.config.remainder_bits as usize + extension as usize;
            let total_bits = prefix_bits + b.mementos.len() * self.memento_bits as usize;
            let count = total_bits.div_ceil(g.width as usize);
            let end = position + count;
            if b.mementos.is_empty()
                || end > image.slots.len()
                || end - 1 - canonical as usize > self.config.max_shift_slots as usize
            {
                return Ok(None);
            }
            let slots = &mut image.slots[position..end];
            let suffix =
                b.fingerprint.value & mask128(b.fingerprint.bits - self.config.quotient_bits);
            let remainder = (suffix >> extension) as u64;
            put_bits(slots, 0, self.config.remainder_bits, g.width, remainder);
            if extension > 0 {
                let mut left = extension;
                let mut at = self.config.remainder_bits as usize;
                while left > 0 {
                    let bits = if at == self.config.remainder_bits as usize {
                        self.memento_bits
                    } else {
                        g.width
                    };
                    left -= bits;
                    put_bits(
                        slots,
                        at,
                        bits,
                        g.width,
                        (suffix >> left) as u64 & bitmask(bits),
                    );
                    at += bits as usize;
                }
                for slot in 0..prefix_bits / g.width as usize {
                    set_flag(&mut image.metadata, (position + slot) as u32, 2);
                }
            }
            for (i, memento) in b.mementos.iter().enumerate() {
                put_bits(
                    slots,
                    prefix_bits + i * self.memento_bits as usize,
                    self.memento_bits,
                    g.width,
                    *memento,
                );
            }
            set_flag(&mut image.metadata, canonical, 0);
            set_flag(&mut image.metadata, (end - 1) as u32, 1);
            if boxes
                .get(index + 1)
                .is_none_or(|next| self.canonical(next.fingerprint) != canonical)
            {
                set_flag(&mut image.metadata, (end - 1) as u32, 2);
            }
            image.used += count as u32;
            position = end;
        }
        if u64::from(image.used) * 100 > u64::from(g.canonical) * 95 {
            return Ok(None);
        }
        Ok(Some(image))
    }
    fn publish(&mut self, storage: &mut dyn Storage, image: &Image, workspace: &mut Workspace) {
        let g = self.geometry();
        self.nodes
            .ensure_nodes(storage, g.bytes() / NODE_BYTES as u64)
            .expect("admitted Aeris allocation failed");
        // Allocated blocks and the immutable metadata/payload gaps start zero.
        // Publish the complete encoded metadata and every slot, including the
        // zeros that clear removed keepsakes, without rewriting those gaps.
        self.nodes
            .write_at(storage, 0, &image.metadata)
            .expect("admitted Aeris metadata write failed");
        let slots_per_span = NODE_BYTES / g.slot_bytes;
        for (span, slots) in image.slots.chunks(slots_per_span).enumerate() {
            let out = &mut workspace.bytes_mut()[..slots.len() * g.slot_bytes];
            for (slot, encoded) in slots.iter().zip(out.chunks_exact_mut(g.slot_bytes)) {
                encoded.copy_from_slice(&slot.to_le_bytes()[..g.slot_bytes]);
            }
            self.nodes
                .write_at(
                    storage,
                    g.data_at + (span * slots_per_span * g.slot_bytes) as u64,
                    out,
                )
                .expect("admitted Aeris write failed");
        }
    }
}

#[derive(Clone, Copy)]
struct Geometry {
    canonical: u32,
    slots: u32,
    width: u8,
    slot_bytes: usize,
    data_at: u64,
}
impl Geometry {
    fn new(quotient: u8, shift: u32, width: u8) -> Self {
        let slots = (1u32 << quotient) + shift;
        let metadata = (slots as u64).div_ceil(64) * 24;
        Self {
            canonical: 1u32 << quotient,
            slots,
            width,
            slot_bytes: (width as usize).div_ceil(8),
            data_at: metadata.div_ceil(NODE_BYTES as u64) * NODE_BYTES as u64,
        }
    }
    fn metadata_bytes(self) -> usize {
        (self.slots as usize).div_ceil(64) * 24
    }
    fn bytes(self) -> u64 {
        (self.data_at + self.slots as u64 * self.slot_bytes as u64).div_ceil(NODE_BYTES as u64)
            * NODE_BYTES as u64
    }
}
struct Image {
    metadata: Vec<u8>,
    slots: Vec<u64>,
    used: u32,
}
const QUERY_METADATA_GROUPS: usize = (AERIS_MAX_SHIFT as usize).div_ceil(64) + 1;
struct QueryRun {
    start: u32,
    end: u32,
    // At most max_shift+1 slots, including an unaligned first metadata word.
    flags: [[u64; 2]; QUERY_METADATA_GROUPS],
}
impl QueryRun {
    fn read(metadata: &mut RunMetadata<'_, '_>, start: u32, end: u32) -> Result<Self> {
        let mut out = Self {
            start,
            end,
            flags: [[0; 2]; QUERY_METADATA_GROUPS],
        };
        for group in start / 64..=end / 64 {
            let at = (group - start / 64) as usize;
            out.flags[at] = [metadata.word(group, 1)?, metadata.word(group, 2)?];
        }
        Ok(out)
    }
    fn flag(&self, slot: u32, lane: usize) -> bool {
        self.flags[(slot / 64 - self.start / 64) as usize][lane] & (1u64 << (slot % 64)) != 0
    }
    fn box_end(&self, start: u32) -> Result<u32> {
        for group in start / 64..=self.end / 64 {
            let mut ends = self.flags[(group - self.start / 64) as usize][0];
            if group == start / 64 {
                ends &= !bitmask((start % 64) as u8);
            }
            if group == self.end / 64 {
                ends &= bitmask((self.end % 64 + 1) as u8);
            }
            if ends != 0 {
                return Ok(group * 64 + ends.trailing_zeros());
            }
        }
        Err(corrupt())
    }
}
fn corrupt() -> Error {
    Error::InvalidInput("Aeris payload invariant")
}
fn prefix(hash: u128, bits: u8) -> AerisFingerprint {
    AerisFingerprint {
        value: hash >> (128 - bits),
        bits,
    }
}
fn matches(fingerprint: AerisFingerprint, hash: u128) -> bool {
    prefix(hash, fingerprint.bits) == fingerprint
}
// Valid keepsakes are prefix-free and sorted by their left-aligned hash
// prefixes. Their disjoint hash intervals therefore have increasing starts;
// only the predecessor of hash can contain it, including at 128-bit widths.
fn matching_box(boxes: &[Keepsake], hash: u128) -> Option<usize> {
    boxes
        .partition_point(|b| b.fingerprint.value << (128 - b.fingerprint.bits) <= hash)
        .checked_sub(1)
        .filter(|at| matches(boxes[*at].fingerprint, hash))
}
fn overlaps(a: AerisFingerprint, b: AerisFingerprint) -> bool {
    if a.bits <= b.bits {
        b.value >> (b.bits - a.bits) == a.value
    } else {
        a.value >> (a.bits - b.bits) == b.value
    }
}
fn mask128(bits: u8) -> u128 {
    if bits == 128 {
        u128::MAX
    } else {
        (1u128 << bits) - 1
    }
}
fn intersects(mementos: &[u64], lower: u64, upper: u64) -> bool {
    mementos.partition_point(|m| *m < lower) < mementos.partition_point(|m| *m <= upper)
}
fn flag(metadata: &[u8], slot: u32, kind: usize) -> bool {
    let at = slot as usize / 64 * 24 + kind * 8 + slot as usize % 64 / 8;
    metadata[at] & (1 << (slot % 8)) != 0
}
fn set_flag(metadata: &mut [u8], slot: u32, kind: usize) {
    let at = slot as usize / 64 * 24 + kind * 8 + slot as usize % 64 / 8;
    metadata[at] |= 1 << (slot % 8);
}
fn put_bits(slots: &mut [u64], at: usize, bits: u8, width: u8, value: u64) {
    for bit in 0..bits as usize {
        let at = at + bit;
        slots[at / width as usize] |= ((value >> bit) & 1) << (at % width as usize);
    }
}
#[cfg(test)]
#[path = "aeris_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "range_filter_fault_tests.rs"]
mod faults;
