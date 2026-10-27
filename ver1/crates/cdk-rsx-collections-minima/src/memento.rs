//! Memento's integer partitioning, RSQF runs and three-case keepsake boxes.
//!
//! Independent implementation of Eslami and Dayan, Memento Filter, §3–4
//! (<https://arxiv.org/abs/2408.05625v3>). This initial implementation has a
//! fixed quotient geometry: it does not implement §5's fluid fingerprints or
//! expansion. Rank/select counts metadata words; updates stage a bounded
//! proposed local cluster instead of using the reference implementation's SIMD shifts.
//! The underlying quotient runs and compressed keepsake encoding are preserved.
//!
//! An authoritative exact set must authorize each insertion and deletion once.
//! Fingerprint collisions retain multiplicity; a positive never proves presence.
//! Payload mutation faults trap and rely on IC rollback. No undo log is kept.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("memento.rs");

use crate::hash::{XXH64_POLICY, xxh64};
use crate::{Collection, Error, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

pub const MEMENTO_POLICY: [u8; 32] = crate::contract(
    "MinimaMementoRsqfKeepsakes/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

/// Hard bounds on transient decoding and metadata scans, in addition to the
/// instance's smaller configured bounds. No operation grows these bounds.
pub const MEMENTO_MAX_QUOTIENT_BITS: u8 = 16;
pub const MEMENTO_MAX_KEYS: u32 = 1 << 20;
pub const MEMENTO_MAX_SHIFT: u32 = 4096;
/// Bounds per-call input/results; decoded proposed state remains bounded by
/// the configured max_keys and geometry. Larger callers use explicit chunks.
pub const MEMENTO_MAX_BATCH_KEYS: usize = 1024;

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MementoConfig {
    pub quotient_bits: u8,
    pub fingerprint_bits: u8,
    /// Maximum inclusive integer range length. Must be in 1..=2^32.
    pub max_range_len: u64,
    pub max_keys: u32,
    /// Maximum distance from a run's canonical slot to its last payload slot.
    pub max_shift_slots: u32,
    pub seed: u64,
}
// SAFETY: inline scalar configuration, with no pointers or transient carriers.
unsafe impl NyxusData for MementoConfig {
    const __NYXUS_POLICY: [u8; 32] = MEMENTO_POLICY;
}

impl MementoConfig {
    /// Include this value-specific contract, MEMENTO_POLICY and the standard
    /// Minima policies in the owning root's admission dependencies.
    pub const fn contract(self) -> [u8; 32] {
        crate::contract(
            "MinimaMementoConfiguration/v1",
            &[],
            &[
                MEMENTO_POLICY,
                crate::width_contract("quotient", self.quotient_bits as usize, &[]),
                crate::width_contract("fingerprint", self.fingerprint_bits as usize, &[]),
                crate::width_contract("range", self.max_range_len as usize, &[]),
                crate::width_contract("keys", self.max_keys as usize, &[]),
                crate::width_contract("shift", self.max_shift_slots as usize, &[]),
                crate::width_contract("seed", self.seed as usize, &[]),
            ],
        )
    }
    fn validate(self) -> Result<u8> {
        if !(1..=MEMENTO_MAX_QUOTIENT_BITS).contains(&self.quotient_bits)
            || !(1..=32).contains(&self.fingerprint_bits)
            || !(1..=1u64 << 32).contains(&self.max_range_len)
            || !(1..=MEMENTO_MAX_KEYS).contains(&self.max_keys)
            || !(1..=MEMENTO_MAX_SHIFT).contains(&self.max_shift_slots)
        {
            return Err(Error::InvalidInput("Memento configuration"));
        }
        Ok((u64::BITS - (self.max_range_len - 1).leading_zeros()) as u8)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum MementoInsert {
    Inserted,
    /// Key, encoded-slot or displacement budget exhausted. No state changed.
    Full,
}

/// Move-only retained authority. Stable bytes contain metadata and encoded
/// keepsakes; every owned block belongs exclusively to this descriptor.
#[repr(C)]
pub struct MementoFilter {
    nodes: Collection,
    config: MementoConfig,
    len: u64,
    used_slots: u32,
    memento_bits: u8,
}
// SAFETY: Collection owns admitted retained authority. All other fields are
// inline scalars. Decoded runs, proposed images and workspace are transient.
unsafe impl NyxusData for MementoFilter {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Keepsake {
    pub fingerprint: u64,
    pub mementos: Vec<u64>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Run {
    pub canonical: u32,
    pub boxes: Vec<Keepsake>,
}

impl MementoFilter {
    pub const CONTRACT: [u8; 32] = MEMENTO_POLICY;

    pub fn new(storage: &mut dyn Storage, config: MementoConfig) -> Result<Self> {
        let memento_bits = config.validate()?;
        Ok(Self {
            nodes: Collection::new(storage)?,
            config,
            len: 0,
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
    pub fn config(&self) -> MementoConfig {
        self.config
    }
    pub fn memento_bits(&self) -> u8 {
        self.memento_bits
    }
    pub fn encoded_slots(&self) -> u32 {
        self.used_slots
    }
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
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

    /// Inclusive bounds. Invalid/reversed or over-budget ranges reject before
    /// reads. At most two integer partitions are searched, including at u64::MAX.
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
        let geometry = self.geometry();
        let mask = bitmask(self.memento_bits);
        let first = lower >> self.memento_bits;
        let last = upper >> self.memento_bits;
        // Locate both possible partition runs before lending the same buffer
        // to payload decoding. Metadata stays borrowed, without a heap copy.
        let mut runs = [None; 2];
        let mut fingerprints = [0; 2];
        {
            let mut metadata = RunMetadata::new(&self.nodes, storage, geometry.slots, 2, workspace);
            for partition in first..=last {
                let (canonical, fingerprint) = self.identity(partition);
                fingerprints[(partition - first) as usize] = fingerprint;
                runs[(partition - first) as usize] =
                    metadata.locate(canonical, self.config.max_shift_slots)?;
            }
        }
        for partition in first..=last {
            let fingerprint = fingerprints[(partition - first) as usize];
            if let Some((start, end)) = runs[(partition - first) as usize] {
                let mut slots = SlotReader::new(
                    &self.nodes,
                    storage,
                    workspace,
                    geometry.data_at,
                    start,
                    end,
                    geometry.slot_bits,
                );
                let low = if partition == first { lower & mask } else { 0 };
                let high = if partition == last {
                    upper & mask
                } else {
                    mask
                };
                if query_slots(
                    &mut slots,
                    self.memento_bits,
                    self.config.fingerprint_bits,
                    self.config.max_keys as usize,
                    fingerprint,
                    low,
                    high,
                )? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Insert one occurrence after exact-set admission. A colliding keepsake
    /// never suppresses an insertion. All expected rejection precedes mutation.
    pub fn try_insert(
        &mut self,
        storage: &mut dyn Storage,
        key: u64,
        workspace: &mut Workspace,
    ) -> Result<MementoInsert> {
        self.nodes.validate(storage)?;
        if self.len >= u64::from(self.config.max_keys) {
            return Ok(MementoInsert::Full);
        }
        let (canonical, fingerprint) = self.identity(key >> self.memento_bits);
        let layout = self.read_layout(storage, workspace)?;
        let at = layout.runs.partition_point(|r| r.canonical < canonical);
        let mut boxes = self.read_run(storage, &layout, at, canonical, workspace)?;
        let memento = key & bitmask(self.memento_bits);
        let at = boxes.partition_point(|b| b.fingerprint < fingerprint);
        if at == boxes.len() || boxes[at].fingerprint != fingerprint {
            boxes.insert(
                at,
                Keepsake {
                    fingerprint,
                    mementos: Vec::new(),
                },
            );
        }
        let mementos = &mut boxes[at].mementos;
        mementos.insert(mementos.partition_point(|m| *m <= memento), memento);
        let encoded = encode_boxes(&boxes, self.memento_bits, self.config.fingerprint_bits);
        let Some(used) = self.replace_run(storage, layout, canonical, &encoded, workspace)? else {
            return Ok(MementoInsert::Full);
        };
        self.len += 1;
        self.used_slots = used;
        Ok(MementoInsert::Inserted)
    }

    /// Presence must be established by the caller's exact set, never by this
    /// filter. Remove exactly once per previously successful insertion.
    pub fn remove_known_present(
        &mut self,
        storage: &mut dyn Storage,
        key: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        let (canonical, fingerprint) = self.identity(key >> self.memento_bits);
        let layout = self.read_layout(storage, workspace)?;
        let at = layout.runs.partition_point(|r| r.canonical < canonical);
        let mut boxes = self.read_run(storage, &layout, at, canonical, workspace)?;
        let memento = key & bitmask(self.memento_bits);
        let Ok(box_at) = boxes.binary_search_by_key(&fingerprint, |b| b.fingerprint) else {
            return Ok(false);
        };
        let Ok(at) = boxes[box_at].mementos.binary_search(&memento) else {
            return Ok(false);
        };
        boxes[box_at].mementos.remove(at);
        if boxes[box_at].mementos.is_empty() {
            boxes.remove(box_at);
        }
        let encoded = encode_boxes(&boxes, self.memento_bits, self.config.fingerprint_bits);
        let used = self
            .replace_run(storage, layout, canonical, &encoded, workspace)?
            .expect("Memento deletion cannot exhaust capacity");
        self.len -= 1;
        self.used_slots = used;
        Ok(true)
    }

    /// Validate every stored run and its global counts explicitly. Ordinary
    /// scalar edits decode their selected quotient and relocate encoded neighbors;
    /// they do not inspect unrelated keepsake payloads.
    pub fn check_integrity(&self, storage: &dyn Storage, workspace: &mut Workspace) -> Result<()> {
        self.read_runs(storage, workspace).map(|_| ())
    }
    /// Apply at most 1,024 exact-authorized insertions in input order. Decode
    /// and validate once, preflight every intermediate capacity, then encode
    /// and publish once. Each Full leaves that attempted insertion unchanged;
    /// earlier successes remain in the proposed result. No persistent state
    /// changes on a returned error. Colliding identities retain multiplicity.
    pub fn try_insert_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[u64],
        workspace: &mut Workspace,
    ) -> Result<Vec<MementoInsert>> {
        if keys.len() > MEMENTO_MAX_BATCH_KEYS {
            return Err(Error::Capacity);
        }
        self.nodes.validate(storage)?;
        let mut results = Vec::new();
        results
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        if keys.is_empty() || self.len >= u64::from(self.config.max_keys) {
            results.resize(keys.len(), MementoInsert::Full);
            return Ok(results);
        }
        let mut runs = self.read_runs(storage, workspace)?;
        let mut len = self.len;
        for &key in keys {
            if len >= u64::from(self.config.max_keys) {
                results.push(MementoInsert::Full);
                continue;
            }
            let (canonical, fingerprint) = self.identity(key >> self.memento_bits);
            let memento = key & bitmask(self.memento_bits);
            let run = runs.partition_point(|r| r.canonical < canonical);
            if runs.get(run).is_none_or(|r| r.canonical != canonical) {
                runs.insert(
                    run,
                    Run {
                        canonical,
                        boxes: Vec::new(),
                    },
                );
            }
            let boxes = &mut runs[run].boxes;
            let at = boxes.partition_point(|b| b.fingerprint < fingerprint);
            if boxes.get(at).is_none_or(|b| b.fingerprint != fingerprint) {
                boxes.insert(
                    at,
                    Keepsake {
                        fingerprint,
                        mementos: Vec::new(),
                    },
                );
            }
            let mementos = &mut boxes[at].mementos;
            mementos.insert(mementos.partition_point(|m| *m <= memento), memento);
            if self.bulk_fits_runs(&runs)? {
                len += 1;
                results.push(MementoInsert::Inserted);
            } else {
                // Discard only this rejected proposed occurrence. This is
                // transient staging, not a stable undo image or transaction.
                assert!(self.bulk_remove_run(&mut runs, key));
                results.push(MementoInsert::Full);
            }
        }
        if len != self.len {
            let image = self
                .encode(&runs)?
                .expect("preflighted Memento batch image");
            self.publish(storage, &image, workspace);
            self.len = len;
            self.used_slots = image.used;
        }
        Ok(results)
    }

    /// Apply exact-authorized removals in input order, returning one presence
    /// result per input. A missing stored identity leaves the proposal unchanged.
    /// Decode/validate and encode/publish each occur at most once; all expected
    /// errors precede publication and mutation backend failures trap.
    pub fn remove_known_present_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[u64],
        workspace: &mut Workspace,
    ) -> Result<Vec<bool>> {
        if keys.len() > MEMENTO_MAX_BATCH_KEYS {
            return Err(Error::Capacity);
        }
        self.nodes.validate(storage)?;
        let mut results = Vec::new();
        results
            .try_reserve_exact(keys.len())
            .map_err(|_| Error::Capacity)?;
        if keys.is_empty() {
            return Ok(results);
        }
        let mut runs = self.read_runs(storage, workspace)?;
        let mut removed = 0;
        for &key in keys {
            let yes = self.bulk_remove_run(&mut runs, key);
            removed += u64::from(yes);
            results.push(yes);
        }
        if removed != 0 {
            let image = self
                .encode(&runs)?
                .expect("Memento batch deletion capacity");
            self.publish(storage, &image, workspace);
            self.len -= removed;
            self.used_slots = image.used;
        }
        Ok(results)
    }

    fn bulk_remove_run(&self, runs: &mut Vec<Run>, key: u64) -> bool {
        let (canonical, fingerprint) = self.identity(key >> self.memento_bits);
        let memento = key & bitmask(self.memento_bits);
        let Ok(run) = runs.binary_search_by_key(&canonical, |r| r.canonical) else {
            return false;
        };
        let boxes = &mut runs[run].boxes;
        let Ok(at) = boxes.binary_search_by_key(&fingerprint, |b| b.fingerprint) else {
            return false;
        };
        let Ok(m) = boxes[at].mementos.binary_search(&memento) else {
            return false;
        };
        boxes[at].mementos.remove(m);
        if boxes[at].mementos.is_empty() {
            boxes.remove(at);
        }
        if boxes.is_empty() {
            runs.remove(run);
        }
        true
    }

    fn bulk_fits_runs(&self, runs: &[Run]) -> Result<bool> {
        let geometry = self.geometry();
        let mut position = 0usize;
        let mut used = 0usize;
        for run in runs {
            let mut count = 0;
            for b in &run.boxes {
                let n = b.mementos.len();
                count += if n <= 2 || b.fingerprint == 0 || self.memento_bits < 2 {
                    n
                } else {
                    // encode_boxes stores two endpoints, then a base-(2^r-1)
                    // count with digits-1 sentinels and n-2 inner mementos.
                    let base = bitmask(self.memento_bits) as usize;
                    let mut left = n - 2;
                    let mut digits = 1;
                    while left >= base {
                        left /= base;
                        digits += 1;
                    }
                    2 + ((n - 2 + 2 * digits - 1) * self.memento_bits as usize)
                        .div_ceil((self.memento_bits + self.config.fingerprint_bits) as usize)
                };
            }
            position = position.max(run.canonical as usize);
            let end = position.checked_add(count).ok_or(Error::Overflow)?;
            if count == 0
                || end > geometry.slots as usize
                || end - 1 - run.canonical as usize > self.config.max_shift_slots as usize
            {
                return Ok(false);
            }
            used += count;
            position = end;
        }
        Ok(used as u64 * 100 <= u64::from(geometry.canonical) * 95)
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }

    fn geometry(&self) -> Geometry {
        Geometry::new(
            self.config.quotient_bits,
            self.config.max_shift_slots,
            self.memento_bits + self.config.fingerprint_bits,
        )
    }
    fn identity(&self, partition: u64) -> (u32, u64) {
        let hash = xxh64(&partition.to_le_bytes(), self.config.seed);
        (
            (hash & bitmask(self.config.quotient_bits)) as u32,
            (hash >> self.config.quotient_bits) & bitmask(self.config.fingerprint_bits),
        )
    }

    fn read_layout(&self, storage: &dyn Storage, workspace: &mut Workspace) -> Result<RunLayout> {
        self.nodes.validate(storage)?;
        let g = self.geometry();
        let metadata = if self.is_empty() {
            vec![0; g.metadata_bytes()]
        } else {
            read_metadata(&self.nodes, storage, g, workspace)?
        };
        let mut runs = Vec::new();
        let mut position = 0;
        let mut used = 0;
        for group in 0..g.canonical.div_ceil(64) {
            let at = group as usize * 16;
            let mut occupied = u64::from_le_bytes(metadata[at..at + 8].try_into().unwrap());
            if group == g.canonical / 64 {
                occupied &= bitmask((g.canonical % 64) as u8);
            }
            while occupied != 0 {
                let canonical = group * 64 + occupied.trailing_zeros();
                occupied &= occupied - 1;
                let start = position.max(canonical);
                let end = find_end(&metadata, start, g.slots)?;
                if end - canonical > self.config.max_shift_slots {
                    return Err(corrupt());
                }
                used += end - start + 1;
                runs.push(RunSpan {
                    canonical,
                    start,
                    end: end + 1,
                });
                position = end + 1;
            }
        }
        if used != self.used_slots {
            return Err(corrupt());
        }
        Ok(RunLayout { metadata, runs })
    }

    fn read_run(
        &self,
        storage: &dyn Storage,
        layout: &RunLayout,
        at: usize,
        canonical: u32,
        workspace: &mut Workspace,
    ) -> Result<Vec<Keepsake>> {
        let Some(run) = layout.runs.get(at).filter(|r| r.canonical == canonical) else {
            return Ok(Vec::new());
        };
        let slots = read_slots(
            &self.nodes,
            storage,
            self.geometry(),
            run.start,
            run.end - 1,
            workspace,
        )?;
        let boxes = decode_boxes(
            &slots,
            self.memento_bits,
            self.config.fingerprint_bits,
            self.config.max_keys as usize,
        )?;
        if boxes.iter().map(|b| b.mementos.len() as u64).sum::<u64>() > self.len {
            return Err(corrupt());
        }
        Ok(boxes)
    }

    fn replace_run(
        &mut self,
        storage: &mut dyn Storage,
        mut layout: RunLayout,
        canonical: u32,
        encoded: &[u64],
        workspace: &mut Workspace,
    ) -> Result<Option<u32>> {
        let g = self.geometry();
        let at = layout.runs.partition_point(|r| r.canonical < canonical);
        let old = layout
            .runs
            .get(at)
            .copied()
            .filter(|r| r.canonical == canonical);
        let old_count = old.map_or(0, |r| r.end - r.start);
        let used = self.used_slots - old_count + encoded.len() as u32;
        if u64::from(used) * 100 > u64::from(g.canonical) * 95 {
            return Ok(None);
        }
        let start = if at == 0 {
            canonical
        } else {
            layout.runs[at - 1].end.max(canonical)
        };
        let mut position = start + encoded.len() as u32;
        if !encoded.is_empty()
            && (position > g.slots || position - 1 - canonical > self.config.max_shift_slots)
        {
            return Ok(None);
        }
        let mut end = position.max(old.map_or(start, |r| r.end));
        let mut moves = Vec::new();
        for run in &layout.runs[at + usize::from(old.is_some())..] {
            let new_start = position.max(run.canonical);
            if new_start == run.start {
                break;
            }
            position = new_start + run.end - run.start;
            if position > g.slots || position - 1 - run.canonical > self.config.max_shift_slots {
                return Ok(None);
            }
            end = end.max(run.end).max(position);
            moves.push((*run, new_start));
        }
        // Stage all reads before allocation or publication. The region is
        // bounded by configured geometry; unrelated clusters remain untouched.
        let before = if self.nodes.block_count() == 0 {
            vec![0; (end - start) as usize]
        } else {
            read_slots(&self.nodes, storage, g, start, end - 1, workspace)?
        };
        let mut after = vec![0; before.len()];
        after[..encoded.len()].copy_from_slice(encoded);
        for (run, new_start) in &moves {
            let source = (run.start - start) as usize;
            let target = (new_start - start) as usize;
            let count = (run.end - run.start) as usize;
            after[target..target + count].copy_from_slice(&before[source..source + count]);
        }
        let metadata_before = layout.metadata.clone();
        if let Some(run) = old {
            clear_flag(&mut layout.metadata, run.end - 1, true);
        }
        clear_flag(&mut layout.metadata, canonical, false);
        for (run, _) in &moves {
            clear_flag(&mut layout.metadata, run.end - 1, true);
        }
        if !encoded.is_empty() {
            set_flag(&mut layout.metadata, canonical, false);
            set_flag(&mut layout.metadata, start + encoded.len() as u32 - 1, true);
        }
        for (run, new_start) in &moves {
            set_flag(
                &mut layout.metadata,
                new_start + run.end - run.start - 1,
                true,
            );
        }
        self.nodes
            .ensure_nodes(storage, g.bytes().div_ceil(NODE_BYTES as u64))
            .expect("admitted Memento allocation failed");
        let mut cursor = 0;
        while cursor < layout.metadata.len() {
            if layout.metadata[cursor] == metadata_before[cursor] {
                cursor += 1;
                continue;
            }
            let first = cursor;
            cursor += 1;
            while cursor < layout.metadata.len()
                && layout.metadata[cursor] != metadata_before[cursor]
            {
                cursor += 1;
            }
            self.nodes
                .write_at(storage, first as u64, &layout.metadata[first..cursor])
                .expect("admitted Memento metadata write failed");
        }
        // Unchanged spans need no write. A changed run remains bounded by one
        // workspace even when packed values straddle a logical node boundary.
        let per_span = NODE_BYTES / g.slot_bytes;
        let mut cursor = 0;
        while cursor < after.len() {
            if before[cursor] == after[cursor] {
                cursor += 1;
                continue;
            }
            let first = cursor;
            cursor += 1;
            while cursor < after.len()
                && cursor - first < per_span
                && before[cursor] != after[cursor]
            {
                cursor += 1;
            }
            let bytes = &mut workspace.bytes_mut()[..(cursor - first) * g.slot_bytes];
            for (slot, encoded) in after[first..cursor]
                .iter()
                .zip(bytes.chunks_exact_mut(g.slot_bytes))
            {
                encoded.copy_from_slice(&slot.to_le_bytes()[..g.slot_bytes]);
            }
            self.nodes
                .write_at(
                    storage,
                    g.data_at + (start as usize + first) as u64 * g.slot_bytes as u64,
                    bytes,
                )
                .expect("admitted Memento write failed");
        }
        Ok(Some(used))
    }
    fn read_runs(&self, storage: &dyn Storage, workspace: &mut Workspace) -> Result<Vec<Run>> {
        self.nodes.validate(storage)?;
        if self.is_empty() {
            return Ok(Vec::new());
        }
        let geometry = self.geometry();
        let metadata = read_metadata(&self.nodes, storage, geometry, workspace)?;
        let mut runs = Vec::new();
        let mut position = 0u32;
        let mut count = 0u64;
        let mut used = 0u32;
        for canonical in 0..geometry.canonical {
            if !flag(&metadata, canonical, false) {
                continue;
            }
            let start = position.max(canonical);
            let end = find_end(&metadata, start, geometry.slots)?;
            let slots = read_slots(&self.nodes, storage, geometry, start, end, workspace)?;
            let boxes = decode_boxes(
                &slots,
                self.memento_bits,
                self.config.fingerprint_bits,
                self.config.max_keys as usize,
            )?;
            count += boxes.iter().map(|b| b.mementos.len() as u64).sum::<u64>();
            if count > self.len {
                return Err(corrupt());
            }
            runs.push(Run { canonical, boxes });
            position = end + 1;
            used += end - start + 1;
        }
        if count != self.len || used != self.used_slots {
            return Err(corrupt());
        }
        Ok(runs)
    }
    fn encode(&self, runs: &[Run]) -> Result<Option<Image>> {
        let geometry = self.geometry();
        let mut image = Image {
            metadata: vec![0; geometry.metadata_bytes()],
            slots: vec![0; geometry.slots as usize],
            used: 0,
        };
        let mut position = 0usize;
        for run in runs {
            position = position.max(run.canonical as usize);
            let encoded = encode_boxes(&run.boxes, self.memento_bits, self.config.fingerprint_bits);
            let end = position.checked_add(encoded.len()).ok_or(Error::Overflow)?;
            if encoded.is_empty()
                || end > image.slots.len()
                || end - 1 - run.canonical as usize > self.config.max_shift_slots as usize
            {
                return Ok(None);
            }
            image.slots[position..end].copy_from_slice(&encoded);
            set_flag(&mut image.metadata, run.canonical, false);
            set_flag(&mut image.metadata, (end - 1) as u32, true);
            image.used += encoded.len() as u32;
            position = end;
        }
        // RSQF's documented maximum nominal load; compression may represent
        // more keys than slots, but does not silently raise payload occupancy.
        if u64::from(image.used) * 100 > u64::from(geometry.canonical) * 95 {
            return Ok(None);
        }
        Ok(Some(image))
    }
    fn publish(&mut self, storage: &mut dyn Storage, image: &Image, workspace: &mut Workspace) {
        let geometry = self.geometry();
        self.nodes
            .ensure_nodes(storage, geometry.bytes().div_ceil(NODE_BYTES as u64))
            .expect("admitted Memento allocation failed");
        // Metadata is already encoded. Block allocation initializes padding to
        // zero, and neither publisher ever writes those padding bytes.
        self.nodes
            .write_at(storage, 0, &image.metadata)
            .expect("admitted Memento metadata write failed");
        let slots_per_span = NODE_BYTES / geometry.slot_bytes;
        for (span, slots) in image.slots.chunks(slots_per_span).enumerate() {
            let out = &mut workspace.bytes_mut()[..slots.len() * geometry.slot_bytes];
            for (slot, encoded) in slots.iter().zip(out.chunks_exact_mut(geometry.slot_bytes)) {
                encoded.copy_from_slice(&slot.to_le_bytes()[..geometry.slot_bytes]);
            }
            self.nodes
                .write_at(
                    storage,
                    geometry.data_at + (span * slots_per_span * geometry.slot_bytes) as u64,
                    out,
                )
                .expect("admitted Memento write failed");
        }
    }
}

pub(crate) fn check_range(lower: u64, upper: u64, maximum: u64) -> Result<()> {
    if lower > upper || upper - lower >= maximum {
        Err(Error::InvalidInput("integer range bound"))
    } else {
        Ok(())
    }
}
pub(crate) const fn bitmask(bits: u8) -> u64 {
    if bits == 64 {
        u64::MAX
    } else if bits == 0 {
        0
    } else {
        (1u64 << bits) - 1
    }
}
fn corrupt() -> Error {
    Error::InvalidInput("Memento payload invariant")
}

#[derive(Clone, Copy)]
struct Geometry {
    canonical: u32,
    slots: u32,
    slot_bits: u8,
    slot_bytes: usize,
    data_at: u64,
}
impl Geometry {
    fn new(quotient: u8, shift: u32, slot_bits: u8) -> Self {
        let slots = (1u32 << quotient) + shift;
        let metadata = (slots as u64).div_ceil(64) * 16;
        Self {
            canonical: 1u32 << quotient,
            slots,
            slot_bits,
            slot_bytes: (slot_bits as usize).div_ceil(8),
            data_at: metadata.div_ceil(NODE_BYTES as u64) * NODE_BYTES as u64,
        }
    }
    fn metadata_bytes(self) -> usize {
        (self.slots as usize).div_ceil(64) * 16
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
#[derive(Clone, Copy)]
struct RunSpan {
    canonical: u32,
    start: u32,
    end: u32,
}
struct RunLayout {
    metadata: Vec<u8>,
    runs: Vec<RunSpan>,
}
fn flag(metadata: &[u8], slot: u32, end: bool) -> bool {
    let at = slot as usize / 64 * 16 + usize::from(end) * 8 + slot as usize % 64 / 8;
    metadata[at] & (1 << (slot % 8)) != 0
}
fn set_flag(metadata: &mut [u8], slot: u32, end: bool) {
    let at = slot as usize / 64 * 16 + usize::from(end) * 8 + slot as usize % 64 / 8;
    metadata[at] |= 1 << (slot % 8);
}
fn clear_flag(metadata: &mut [u8], slot: u32, end: bool) {
    let at = slot as usize / 64 * 16 + usize::from(end) * 8 + slot as usize % 64 / 8;
    metadata[at] &= !(1 << (slot % 8));
}
fn find_end(metadata: &[u8], start: u32, bound: u32) -> Result<u32> {
    for group in start / 64..bound.div_ceil(64) {
        let at = group as usize * 16 + 8;
        let mut ends = u64::from_le_bytes(metadata[at..at + 8].try_into().unwrap());
        if group == start / 64 {
            ends &= !bitmask((start % 64) as u8);
        }
        if group == bound / 64 {
            ends &= bitmask((bound % 64) as u8);
        }
        if ends != 0 {
            return Ok(group * 64 + ends.trailing_zeros());
        }
    }
    Err(corrupt())
}
/// One operation's borrowed window. Coalesce its needed span within the current
/// logical node. Nonmonotonic probes can replace and refetch this window; the
/// slot reader retains adjacent scalars for packed node crossings. Nothing
/// outlives the workspace loan and no cache survives a call or mutation.
pub(crate) struct ReadSpan<'a, 'w> {
    nodes: &'a Collection,
    storage: &'a dyn Storage,
    workspace: &'a mut Workspace<'w>,
    first: u64,
    end: u64,
    loaded_at: u64,
    loaded_len: usize,
}
impl<'a, 'w> ReadSpan<'a, 'w> {
    pub(crate) fn new(
        nodes: &'a Collection,
        storage: &'a dyn Storage,
        workspace: &'a mut Workspace<'w>,
        first: u64,
        end: u64,
    ) -> Self {
        Self {
            nodes,
            storage,
            workspace,
            first,
            end,
            loaded_at: 0,
            loaded_len: 0,
        }
    }
    fn fetch(&mut self, at: u64) -> Result<()> {
        if at < self.first || at >= self.end {
            return Err(corrupt());
        }
        if self.loaded_len != 0
            && self.loaded_at <= at
            && at < self.loaded_at + self.loaded_len as u64
        {
            return Ok(());
        }
        let node = at / NODE_BYTES as u64 * NODE_BYTES as u64;
        self.loaded_at = self.first.max(node);
        self.loaded_len = (self.end.min(node + NODE_BYTES as u64) - self.loaded_at) as usize;
        self.nodes.read_at(
            self.storage,
            self.loaded_at,
            &mut self.workspace.bytes_mut()[..self.loaded_len],
        )
    }
    pub(crate) fn value(&mut self, at: u64, width: usize) -> Result<u64> {
        if width > 8
            || at
                .checked_add(width as u64)
                .is_none_or(|end| end > self.end)
        {
            return Err(corrupt());
        }
        self.fetch(at)?;
        let offset = (at - self.loaded_at) as usize;
        let take = width.min(self.loaded_len - offset);
        if take == width {
            return Ok(decode_value(
                &self.workspace.bytes()[offset..offset + width],
            ));
        }
        let mut encoded = [0; 8];
        encoded[..take].copy_from_slice(&self.workspace.bytes()[offset..offset + take]);
        if take < width {
            self.fetch(at + take as u64)?;
            encoded[take..width].copy_from_slice(&self.workspace.bytes()[..width - take]);
        }
        Ok(u64::from_le_bytes(encoded))
    }
    /// Metadata lanes are eight-byte aligned and never cross a logical node.
    /// Decode that fixed span directly instead of staging a variable-width
    /// slot through a zero-filled temporary and a copy.
    fn word(&mut self, at: u64) -> Result<u64> {
        if at.checked_add(8).is_none_or(|end| end > self.end) {
            return Err(corrupt());
        }
        self.fetch(at)?;
        let offset = (at - self.loaded_at) as usize;
        Ok(u64::from_le_bytes(
            self.workspace.bytes()[offset..offset + 8]
                .try_into()
                .unwrap(),
        ))
    }
}

fn decode_value(bytes: &[u8]) -> u64 {
    match bytes.len() {
        0 => 0,
        1 => u64::from(bytes[0]),
        2 => u64::from(u16::from_le_bytes(bytes.try_into().unwrap())),
        3 => {
            u64::from(u16::from_le_bytes(bytes[..2].try_into().unwrap()))
                | (u64::from(bytes[2]) << 16)
        }
        4 => u64::from(u32::from_le_bytes(bytes.try_into().unwrap())),
        5 => {
            u64::from(u32::from_le_bytes(bytes[..4].try_into().unwrap()))
                | (u64::from(bytes[4]) << 32)
        }
        6 => {
            u64::from(u32::from_le_bytes(bytes[..4].try_into().unwrap()))
                | (u64::from(u16::from_le_bytes(bytes[4..].try_into().unwrap())) << 32)
        }
        7 => {
            u64::from(u32::from_le_bytes(bytes[..4].try_into().unwrap()))
                | (u64::from(u16::from_le_bytes(bytes[4..6].try_into().unwrap())) << 32)
                | (u64::from(bytes[6]) << 48)
        }
        8 => u64::from_le_bytes(bytes.try_into().unwrap()),
        _ => unreachable!(),
    }
}

/// RSQF occupied and run-end rank/select. Aeris has a third lane: its run-end
/// mask is keepsake-end AND extension. Count complete words instead of walking
/// every canonical slot and every earlier run's payload displacement.
pub(crate) struct RunMetadata<'a, 'w> {
    bytes: ReadSpan<'a, 'w>,
    slots: u32,
    lanes: u64,
}
impl<'a, 'w> RunMetadata<'a, 'w> {
    pub(crate) fn new(
        nodes: &'a Collection,
        storage: &'a dyn Storage,
        slots: u32,
        lanes: u64,
        workspace: &'a mut Workspace<'w>,
    ) -> Self {
        Self {
            bytes: ReadSpan::new(
                nodes,
                storage,
                workspace,
                0,
                u64::from(slots).div_ceil(64) * lanes * 8,
            ),
            slots,
            lanes,
        }
    }
    pub(crate) fn word(&mut self, group: u32, lane: u64) -> Result<u64> {
        self.bytes.word((u64::from(group) * self.lanes + lane) * 8)
    }
    fn run_ends(&mut self, group: u32) -> Result<u64> {
        let ends = self.word(group, 1)?;
        Ok(if self.lanes == 3 {
            ends & self.word(group, 2)?
        } else {
            ends
        })
    }
    pub(crate) fn locate(&mut self, canonical: u32, max_shift: u32) -> Result<Option<(u32, u32)>> {
        let group = canonical / 64;
        let bit = canonical % 64;
        let occupied = self.word(group, 0)?;
        if occupied & (1u64 << bit) == 0 {
            return Ok(None);
        }
        let mut rank = 0u32;
        let mut ends_before = 0u32;
        for before in 0..group {
            rank += self.word(before, 0)?.count_ones();
            ends_before += self.run_ends(before)?.count_ones();
        }
        rank += (occupied & bitmask((bit + 1) as u8)).count_ones();
        ends_before += (self.run_ends(group)? & bitmask(bit as u8)).count_ones();
        let mut left = rank
            .checked_sub(ends_before)
            .filter(|n| *n > 0)
            .ok_or_else(corrupt)?;
        let bound = canonical.saturating_add(max_shift).min(self.slots - 1);
        let mut previous = None;
        for at in group..=bound / 64 {
            let mut ends = self.run_ends(at)?;
            if at == group {
                ends &= !bitmask(bit as u8);
            }
            if at == bound / 64 {
                ends &= bitmask((bound % 64 + 1) as u8);
            }
            let count = ends.count_ones();
            if count < left {
                left -= count;
                if ends != 0 {
                    previous = Some(at * 64 + 63 - ends.leading_zeros());
                }
                continue;
            }
            while left > 1 {
                let end = ends.trailing_zeros();
                previous = Some(at * 64 + end);
                ends &= ends - 1;
                left -= 1;
            }
            let end = at * 64 + ends.trailing_zeros();
            let start = previous.map_or(canonical, |end| (end + 1).max(canonical));
            return Ok(Some((start, end)));
        }
        Err(corrupt())
    }
}

pub(crate) struct SlotReader<'a, 'w> {
    bytes: ReadSpan<'a, 'w>,
    first: u64,
    count: u32,
    width: u8,
    slot_bytes: usize,
    recent: [Option<(u32, u64)>; 2],
}
impl<'a, 'w> SlotReader<'a, 'w> {
    pub(crate) fn new(
        nodes: &'a Collection,
        storage: &'a dyn Storage,
        workspace: &'a mut Workspace<'w>,
        data_at: u64,
        start: u32,
        end: u32,
        width: u8,
    ) -> Self {
        let slot_bytes = (width as usize).div_ceil(8);
        let first = data_at + u64::from(start) * slot_bytes as u64;
        let count = end - start + 1;
        Self {
            bytes: ReadSpan::new(
                nodes,
                storage,
                workspace,
                first,
                first + u64::from(count) * slot_bytes as u64,
            ),
            first,
            count,
            width,
            slot_bytes,
            recent: [None; 2],
        }
    }
    pub(crate) fn len(&self) -> u32 {
        self.count
    }
    pub(crate) fn slot(&mut self, at: u32) -> Result<u64> {
        if at >= self.count {
            return Err(corrupt());
        }
        if let Some((_, value)) = self.recent.iter().flatten().find(|(slot, _)| *slot == at) {
            return Ok(*value);
        }
        let value = self.bytes.value(
            self.first + u64::from(at) * self.slot_bytes as u64,
            self.slot_bytes,
        )? & bitmask(self.width);
        // Adjacent packed chunks and compression lookahead can reuse a slot
        // that straddles two nodes without fetching its first node again.
        self.recent[0] = self.recent[1];
        self.recent[1] = Some((at, value));
        Ok(value)
    }
    pub(crate) fn bits(&mut self, at: usize, bits: u8) -> Result<u64> {
        if at + bits as usize > self.count as usize * self.width as usize {
            return Err(corrupt());
        }
        let slot = at / self.width as usize;
        let shift = at % self.width as usize;
        let mut value = self.slot(slot as u32)? >> shift;
        if shift + bits as usize > self.width as usize {
            value |= self.slot(slot as u32 + 1)? << (self.width as usize - shift);
        }
        Ok(value & bitmask(bits))
    }
}

fn query_slots(
    slots: &mut SlotReader<'_, '_>,
    r: u8,
    f: u8,
    maximum: usize,
    query: u64,
    low: u64,
    high: u64,
) -> Result<bool> {
    let width = r + f;
    let mask = bitmask(r);
    let mut position = 0u32;
    let mut total = 0usize;
    let mut previous_fingerprint = None;
    let mut found = false;
    while position < slots.len() {
        let first = slots.slot(position)?;
        let fingerprint = first >> r;
        if previous_fingerprint.is_some_and(|old| old >= fingerprint) {
            return Err(corrupt());
        }
        previous_fingerprint = Some(fingerprint);
        let mut previous = first & mask;
        found |= fingerprint == query && low <= previous && previous <= high;
        let mut count = 1usize;
        if fingerprint != 0
            && r >= 2
            && position + 1 < slots.len()
            && slots.slot(position + 1)? >> r == 0
        {
            let largest = slots.slot(position + 1)? & mask;
            let inner_at = (position as usize + 2) * width as usize;
            let mut sentinels = 0usize;
            while slots.bits(inner_at + sentinels * r as usize, r)? == mask {
                sentinels += 1;
                if sentinels > 32 {
                    return Err(corrupt());
                }
            }
            let mut inner_count = 0u64;
            for i in 0..=sentinels {
                let digit = slots.bits(inner_at + (sentinels + i) * r as usize, r)?;
                if digit >= mask {
                    return Err(corrupt());
                }
                inner_count = inner_count
                    .checked_mul(mask)
                    .and_then(|v| v.checked_add(digit))
                    .ok_or_else(corrupt)?;
            }
            let inner_count = usize::try_from(inner_count).map_err(|_| corrupt())?;
            if inner_count == 0 || inner_count > maximum.saturating_sub(total + 2) {
                return Err(corrupt());
            }
            let chunks = sentinels * 2 + 1;
            for i in 0..inner_count {
                let memento = slots.bits(inner_at + (chunks + i) * r as usize, r)?;
                if memento < previous {
                    return Err(corrupt());
                }
                found |= fingerprint == query && low <= memento && memento <= high;
                previous = memento;
            }
            if largest < previous {
                return Err(corrupt());
            }
            found |= fingerprint == query && low <= largest && largest <= high;
            count += inner_count + 1;
            position += 2 + ((chunks + inner_count) * r as usize).div_ceil(width as usize) as u32;
        } else {
            position += 1;
            while position < slots.len() {
                let value = slots.slot(position)?;
                if value >> r != fingerprint {
                    break;
                }
                let memento = value & mask;
                if memento < previous {
                    return Err(corrupt());
                }
                found |= fingerprint == query && low <= memento && memento <= high;
                previous = memento;
                count += 1;
                position += 1;
            }
            if fingerprint != 0 && r >= 2 && count > 2 {
                return Err(corrupt());
            }
        }
        total += count;
        if total > maximum {
            return Err(corrupt());
        }
    }
    Ok(found)
}
fn read_metadata(
    nodes: &Collection,
    storage: &dyn Storage,
    geometry: Geometry,
    workspace: &mut Workspace,
) -> Result<Vec<u8>> {
    let mut out = vec![0; geometry.metadata_bytes()];
    for (node, chunk) in out.chunks_mut(NODE_BYTES).enumerate() {
        chunk.copy_from_slice(&nodes.read_node(storage, node as u64, workspace)?[..chunk.len()]);
    }
    Ok(out)
}
fn read_slots(
    nodes: &Collection,
    storage: &dyn Storage,
    geometry: Geometry,
    start: u32,
    end: u32,
    workspace: &mut Workspace,
) -> Result<Vec<u64>> {
    let mut out = Vec::with_capacity((end - start + 1) as usize);
    let first = geometry.data_at + u64::from(start) * geometry.slot_bytes as u64;
    let total = (end - start + 1) as usize * geometry.slot_bytes;
    // Borrow one aligned node at a time. The slot width is fixed, but its byte
    // lanes may straddle adjacent nodes; the small carry is transient.
    let mut encoded = [0u8; 8];
    let mut lane = 0;
    let mut position = first;
    while position < first + total as u64 {
        let node = position / NODE_BYTES as u64;
        let offset = position as usize % NODE_BYTES;
        let bytes = nodes.read_node(storage, node, workspace)?;
        let take = (NODE_BYTES - offset).min((first + total as u64 - position) as usize);
        for byte in &bytes[offset..offset + take] {
            encoded[lane] = *byte;
            lane += 1;
            if lane == geometry.slot_bytes {
                out.push(u64::from_le_bytes(encoded) & bitmask(geometry.slot_bits));
                encoded.fill(0);
                lane = 0;
            }
        }
        position += take as u64;
    }
    Ok(out)
}

fn encode_boxes(boxes: &[Keepsake], r: u8, f: u8) -> Vec<u64> {
    let width = r + f;
    let mut out = Vec::new();
    for b in boxes {
        let pair = |m| (b.fingerprint << r) | m;
        if b.mementos.len() <= 2 || b.fingerprint == 0 || r < 2 {
            out.extend(b.mementos.iter().map(|m| pair(*m)));
        } else {
            out.push(pair(b.mementos[0]));
            out.push(*b.mementos.last().unwrap());
            let count = b.mementos.len() - 2;
            let mut digits = Vec::new();
            let base = bitmask(r);
            let mut left = count as u64;
            loop {
                digits.push(left % base);
                left /= base;
                if left == 0 {
                    break;
                }
            }
            let mut chunks = vec![base; digits.len() - 1];
            chunks.extend(digits.into_iter().rev());
            chunks.extend_from_slice(&b.mementos[1..b.mementos.len() - 1]);
            let at = out.len();
            out.resize(at + (chunks.len() * r as usize).div_ceil(width as usize), 0);
            for (i, chunk) in chunks.into_iter().enumerate() {
                put_bits(&mut out[at..], i * r as usize, r, width, chunk);
            }
        }
    }
    out
}
fn decode_boxes(slots: &[u64], r: u8, f: u8, maximum: usize) -> Result<Vec<Keepsake>> {
    let width = r + f;
    let mask = bitmask(r);
    let mut out: Vec<Keepsake> = Vec::new();
    let mut position = 0;
    let mut total = 0;
    while position < slots.len() {
        let fingerprint = slots[position] >> r;
        if out.last().is_some_and(|b| b.fingerprint >= fingerprint) {
            return Err(corrupt());
        }
        let mut mementos = vec![slots[position] & mask];
        if fingerprint != 0 && r >= 2 && position + 1 < slots.len() && slots[position + 1] >> r == 0
        {
            let largest = slots[position + 1] & mask;
            let inner = &slots[position + 2..];
            let mut sentinels = 0usize;
            while get_bits(inner, sentinels * r as usize, r, width)? == mask {
                sentinels += 1;
                if sentinels > 32 {
                    return Err(corrupt());
                }
            }
            let mut count = 0u64;
            for i in 0..=sentinels {
                let digit = get_bits(inner, (sentinels + i) * r as usize, r, width)?;
                if digit >= mask {
                    return Err(corrupt());
                }
                count = count
                    .checked_mul(mask)
                    .and_then(|v| v.checked_add(digit))
                    .ok_or_else(corrupt)?;
            }
            let count = usize::try_from(count).map_err(|_| corrupt())?;
            if count == 0 || count > maximum.saturating_sub(total + 2) {
                return Err(corrupt());
            }
            let chunks = sentinels * 2 + 1;
            for i in 0..count {
                mementos.push(get_bits(inner, (chunks + i) * r as usize, r, width)?);
            }
            mementos.push(largest);
            position += 2 + ((chunks + count) * r as usize).div_ceil(width as usize);
        } else {
            position += 1;
            while position < slots.len() && slots[position] >> r == fingerprint {
                mementos.push(slots[position] & mask);
                position += 1;
            }
            if fingerprint != 0 && r >= 2 && mementos.len() > 2 {
                return Err(corrupt());
            }
        }
        total += mementos.len();
        if total > maximum || mementos.windows(2).any(|p| p[0] > p[1]) {
            return Err(corrupt());
        }
        out.push(Keepsake {
            fingerprint,
            mementos,
        });
    }
    Ok(out)
}
fn put_bits(slots: &mut [u64], at: usize, bits: u8, width: u8, value: u64) {
    for bit in 0..bits as usize {
        let at = at + bit;
        slots[at / width as usize] |= ((value >> bit) & 1) << (at % width as usize);
    }
}
fn get_bits(slots: &[u64], at: usize, bits: u8, width: u8) -> Result<u64> {
    if at + bits as usize > slots.len() * width as usize {
        return Err(corrupt());
    }
    let mut out = 0;
    for bit in 0..bits as usize {
        let position = at + bit;
        out |= ((slots[position / width as usize] >> (position % width as usize)) & 1) << bit;
    }
    Ok(out)
}

#[cfg(test)]
#[path = "memento_tests.rs"]
mod tests;
