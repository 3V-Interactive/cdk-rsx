// SPDX-License-Identifier: Apache-2.0
//! Complete ZOR membership filter: deterministic peeling plus exceptional keys.
//!
//! Antoine Limasset, *ZOR Filters: Fast and Smaller Than Fuse Filters*,
//! SEA 2026, 15 June 2026, DOI 10.4230/LIPIcs.SEA.2026.24:
//! <https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.SEA.2026.24>.
//! Reference reviewed: <https://github.com/Malfoy/ZOR>, revision
//! `2967cc4907de2af753a7208ef2c566fe045c8d41`. No license is supplied by
//! that repository; no reference source is copied here. This implementation is
//! independently written from paper Sections 2.1–2.4. The paper is CC-BY4.0.
//!
//! Each key touches five consecutive power-of-two segments. Degree-one edges
//! peel normally. When blocked, select a minimum-positive-degree cell, keep its
//! first active key in sorted hash order, and abandon its other incident keys.
//! Intrusive degree buckets avoid repeated whole-graph scans. Each intervention
//! and peel removes keys, so there is no probabilistic restart or retry loop.
//! Reversed peel order assigns LE u16 main fingerprints.
//!
//! **The auxiliary is mandatory.** Every abandoned hash missed by the completed
//! main filter is stored in a sorted 64-bit auxiliary. A retained page-maxima
//! directory selects one auxiliary node; a main miss consults that node. This
//! implements the paper's two-stage semantics, with a larger auxiliary than its
//! prototype's Fuse F+8-bit filter and without the interleaved prototype layout.
//! This module exposes no false-negative "pure ZOR" variant. Canonical hash
//! collisions can add positives but cannot lose admitted keys.
//!
//! Under uniform nonmember hashes, the nominal main error is 2^-16; the
//! auxiliary contributes at most auxiliary_len/2^64 by a union bound. These are
//! fingerprint-model estimates, not adversarial guarantees. Original keys are
//! not retained. A positive answer requires an authoritative exact lookup.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("zor.rs");

use crate::hash::{XXH64_POLICY, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};
use core::marker::PhantomData;

type RetainedVec<T> = std::vec::Vec<T, Nyxus>;
const ARITY: usize = 5;
const MAIN_PER_NODE: u32 = (NODE_BYTES / 2) as u32;
const AUX_PER_NODE: usize = NODE_BYTES / 8;
const NONE: u32 = u32::MAX;
const _: () = assert!(NODE_BYTES.is_multiple_of(8));

pub const ZOR_POLICY: [u8; 32] = crate::contract(
    "MinimaZOR/arity5/xxh64/splitmix-addresses/u16-main/u64-sorted-aux/min-degree-first/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

#[derive(Clone, Copy, Debug)]
pub struct ZorBuildConfig {
    pub max_entries: usize,
    pub max_cells: u32,
    pub max_auxiliary_entries: usize,
    /// Extra backing upper bound: 49*n + 18*cells +
    /// 8*ceil(n/512) + 8 bytes. Excludes consumed input keys, allocator
    /// bookkeeping, fixed stack and the shared node workspace; includes
    /// retained auxiliary directory backing while scratch remains live.
    pub max_work_bytes: usize,
    /// Power of two in 1..=65536. Five consecutive segments per key.
    pub segment_length: u32,
    /// Main cell target in thousandths of n, rounded to whole segments and
    /// at least five segments. Lower targets increase mandatory auxiliary work.
    pub main_cells_per_mille: u16,
    pub seed: u64,
}
impl Default for ZorBuildConfig {
    fn default() -> Self {
        Self {
            max_entries: 1_048_576,
            max_cells: 2_097_152,
            max_auxiliary_entries: 1_048_576,
            max_work_bytes: 128 * 1024 * 1024,
            segment_length: 256,
            main_cells_per_mille: 1000,
            seed: 0x5a4f_5232_3032_3635,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZorBuildError {
    InvalidConfig,
    Capacity,
    WorkLimit,
    DuplicateKey,
    Storage(Error),
}
impl From<Error> for ZorBuildError {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}
impl core::fmt::Display for ZorBuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ZorBuildError {}
pub type ZorBuildResult<T> = core::result::Result<T, ZorBuildError>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZorBuildStats {
    pub entries: u64,
    pub main_cells: u32,
    pub main_bytes: u64,
    pub segment_length: u32,
    pub segments: u32,
    pub kept: u32,
    pub abandoned: u32,
    pub interventions: u32,
    pub auxiliary_entries: u32,
    pub auxiliary_bytes: u64,
    pub auxiliary_directory_bytes: usize,
    pub work_bytes: usize,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Geometry {
    length: u32,
    segments: u32,
    cells: u32,
}
impl Geometry {
    fn positions(self, hash: u64) -> [u32; ARITY] {
        let starts = self.segments - ARITY as u32 + 1;
        let first =
            ((u128::from(mixed(hash ^ 0x2f97_c583_84aa_0d11)) * u128::from(starts)) >> 64) as u32;
        core::array::from_fn(|i| {
            let lane = hash.wrapping_add((i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            (first + i as u32) * self.length + (mixed(lane) as u32 & (self.length - 1))
        })
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Link {
    key: u32,
    pivot: u32,
}
const _: () = assert!(core::mem::size_of::<Link>() == 8);

/// Move-only owner of both the main and exceptional-key stable payloads.
/// The auxiliary page directory is retained metadata, separate from payload.
#[repr(C)]
pub struct FrozenZor<K: FixedKey> {
    collection: Collection,
    auxiliary_max: RetainedVec<u64>,
    seed: u64,
    entries: u64,
    geometry: Geometry,
    kept: u32,
    abandoned: u32,
    interventions: u32,
    auxiliary_entries: u32,
    work_bytes: usize,
    key: PhantomData<fn() -> K>,
}
// SAFETY: Collection and Nyxus auxiliary directory own complete retained
// backing. Remaining fields are inline scalars and a zero-size marker.
unsafe impl<K: FixedKey> NyxusData for FrozenZor<K> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}
impl<K: FixedKey> FrozenZor<K> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaFrozenZor/FixedKey/v1",
        &[],
        &[ZOR_POLICY, K::CONTRACT],
    );

    /// Build a complete filter from the exact set. Every input key is verified
    /// against the completed main plus auxiliary before stable allocation.
    /// Expected admission failures leave any existing owner untouched. Once
    /// stable writes start, provider failures trap for IC rollback.
    pub fn build(
        storage: &mut dyn Storage,
        mut keys: Vec<K>,
        config: ZorBuildConfig,
        workspace: &mut Workspace,
    ) -> ZorBuildResult<Self> {
        const {
            assert!(K::WIDTH <= NODE_BYTES, "ZOR key exceeds workspace");
        }
        if !config.segment_length.is_power_of_two()
            || config.segment_length > 65536
            || !(1..=2000).contains(&config.main_cells_per_mille)
        {
            return Err(ZorBuildError::InvalidConfig);
        }
        if keys.len() > config.max_entries || keys.len() > u32::MAX as usize / ARITY {
            return Err(ZorBuildError::Capacity);
        }
        let geometry = geometry(keys.len(), config)?;
        if geometry.cells > config.max_cells {
            return Err(ZorBuildError::Capacity);
        }
        let work_bytes = work_bytes(keys.len(), geometry.cells)?;
        if work_bytes > config.max_work_bytes {
            return Err(ZorBuildError::WorkLimit);
        }
        keys.sort_unstable();
        if keys.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(ZorBuildError::DuplicateKey);
        }
        let mut hashes = reserved(keys.len())?;
        for key in &keys {
            hashes.push(hash_key(key, config.seed, workspace));
        }
        hashes.sort_unstable();
        let mut builder = Builder::new(hashes, geometry)?;
        builder.peel();
        builder.assign();
        let mut auxiliary = reserved(keys.len())?;
        for (index, &hash) in builder.hashes.iter().enumerate() {
            if builder.state[index] == 2
                && !main_matches(&builder.values, geometry, hash)
                && auxiliary.last() != Some(&hash)
            {
                auxiliary.push(hash);
            }
        }
        if auxiliary.len() > config.max_auxiliary_entries {
            return Err(ZorBuildError::Capacity);
        }
        for key in &keys {
            let hash = hash_key(key, config.seed, workspace);
            assert!(
                main_matches(&builder.values, geometry, hash)
                    || auxiliary.binary_search(&hash).is_ok(),
                "complete ZOR verification failed"
            );
        }
        let mut auxiliary_max = RetainedVec::new_in(Nyxus);
        auxiliary_max
            .try_reserve_exact(auxiliary.len().div_ceil(AUX_PER_NODE))
            .map_err(|_| ZorBuildError::WorkLimit)?;
        for page in auxiliary.chunks(AUX_PER_NODE) {
            auxiliary_max.push(*page.last().unwrap());
        }
        let mut collection = Collection::new(storage)?;
        let main_nodes = u64::from(geometry.cells).div_ceil(MAIN_PER_NODE as u64);
        let auxiliary_nodes = auxiliary.len().div_ceil(AUX_PER_NODE) as u64;
        collection.ensure_nodes(storage, main_nodes + auxiliary_nodes)?;
        for (page, chunk) in builder.values.chunks(MAIN_PER_NODE as usize).enumerate() {
            let bytes = &mut workspace.bytes_mut()[..chunk.len() * 2];
            for (i, value) in chunk.iter().enumerate() {
                bytes[2 * i..2 * i + 2].copy_from_slice(&value.to_le_bytes());
            }
            collection
                .write_at(storage, page as u64 * NODE_BYTES as u64, bytes)
                .unwrap_or_else(|error| panic!("ZOR stable write failed: {error}"));
        }
        for (page, chunk) in auxiliary.chunks(AUX_PER_NODE).enumerate() {
            let bytes = &mut workspace.bytes_mut()[..chunk.len() * 8];
            for (i, value) in chunk.iter().enumerate() {
                bytes[8 * i..8 * i + 8].copy_from_slice(&value.to_le_bytes());
            }
            collection
                .write_at(
                    storage,
                    (main_nodes + page as u64) * NODE_BYTES as u64,
                    bytes,
                )
                .unwrap_or_else(|error| panic!("ZOR auxiliary stable write failed: {error}"));
        }
        Ok(Self {
            collection,
            auxiliary_max,
            seed: config.seed,
            entries: keys.len() as u64,
            geometry,
            kept: builder.order.len() as u32,
            abandoned: builder.abandoned,
            interventions: builder.interventions,
            auxiliary_entries: auxiliary.len() as u32,
            work_bytes,
            key: PhantomData,
        })
    }
    pub fn replace(
        &mut self,
        storage: &mut dyn Storage,
        keys: Vec<K>,
        config: ZorBuildConfig,
        workspace: &mut Workspace,
    ) -> ZorBuildResult<()> {
        self.collection.validate(storage)?;
        *self = Self::build(storage, keys, config, workspace)?;
        Ok(())
    }
    /// No false negatives for admitted keys. A positive result, including an
    /// auxiliary match, must be confirmed using the authoritative exact set.
    pub fn may_contain(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if self.is_empty() {
            self.collection.validate(storage)?;
            return Ok(false);
        }
        let hash = hash_key(key, self.seed, workspace);
        if self.main_match_hash(storage, hash, workspace)? {
            return Ok(true);
        }
        let page = self
            .auxiliary_max
            .partition_point(|&maximum| maximum < hash);
        if page == self.auxiliary_max.len() {
            return Ok(false);
        }
        let count = (self.auxiliary_entries as usize - page * AUX_PER_NODE).min(AUX_PER_NODE);
        let offset = (u64::from(self.geometry.cells).div_ceil(MAIN_PER_NODE as u64) + page as u64)
            * NODE_BYTES as u64;
        let bytes = &mut workspace.bytes_mut()[..count * 8];
        self.collection.read_at(storage, offset, bytes)?;
        let mut low = 0;
        let mut high = count;
        while low < high {
            let middle = low + (high - low) / 2;
            let value = u64::from_le_bytes(bytes[8 * middle..8 * middle + 8].try_into().unwrap());
            if value < hash {
                low = middle + 1;
            } else if value > hash {
                high = middle;
            } else {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn main_match_hash(
        &self,
        storage: &dyn Storage,
        hash: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        let cells = self.geometry.positions(hash);
        let mut answer = fingerprint(hash);
        let mut first = 0;
        while first < ARITY {
            let mut end = first + 1;
            while end < ARITY && cells[end] / MAIN_PER_NODE == cells[first] / MAIN_PER_NODE {
                end += 1;
            }
            let low = cells[first];
            let span = (cells[end - 1] - low + 1) as usize * 2;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.collection
                .read_at(storage, u64::from(low) * 2, bytes)?;
            for &cell in &cells[first..end] {
                let at = (cell - low) as usize * 2;
                answer ^= u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
            }
            first = end;
        }
        Ok(answer == 0)
    }
    pub const fn len(&self) -> u64 {
        self.entries
    }
    pub const fn is_empty(&self) -> bool {
        self.entries == 0
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }
    pub fn stats(&self) -> ZorBuildStats {
        ZorBuildStats {
            entries: self.entries,
            main_cells: self.geometry.cells,
            main_bytes: u64::from(self.geometry.cells) * 2,
            segment_length: self.geometry.length,
            segments: self.geometry.segments,
            kept: self.kept,
            abandoned: self.abandoned,
            interventions: self.interventions,
            auxiliary_entries: self.auxiliary_entries,
            auxiliary_bytes: u64::from(self.auxiliary_entries) * 8,
            auxiliary_directory_bytes: self.auxiliary_max.capacity() * 8,
            work_bytes: self.work_bytes,
        }
    }
}
fn geometry(entries: usize, config: ZorBuildConfig) -> ZorBuildResult<Geometry> {
    if entries == 0 {
        return Ok(Geometry {
            length: config.segment_length,
            segments: 0,
            cells: 0,
        });
    }
    let requested = (entries as u64 * u64::from(config.main_cells_per_mille)).div_ceil(1000);
    let segments = requested
        .div_ceil(u64::from(config.segment_length))
        .max(ARITY as u64);
    let cells = segments * u64::from(config.segment_length);
    if cells >= u64::from(u32::MAX) {
        return Err(ZorBuildError::Capacity);
    }
    Ok(Geometry {
        length: config.segment_length,
        segments: segments as u32,
        cells: cells as u32,
    })
}
fn work_bytes(n: usize, cells: u32) -> ZorBuildResult<usize> {
    n.checked_mul(49)
        .and_then(|sum| sum.checked_add(cells as usize * 18))
        .and_then(|sum| sum.checked_add(n.div_ceil(AUX_PER_NODE) * 8 + 8))
        .ok_or(ZorBuildError::WorkLimit)
}
fn reserved<T>(len: usize) -> ZorBuildResult<Vec<T>> {
    let mut out = Vec::new();
    out.try_reserve_exact(len)
        .map_err(|_| ZorBuildError::WorkLimit)?;
    Ok(out)
}
fn zeroed<T: Copy>(len: usize, value: T) -> ZorBuildResult<Vec<T>> {
    let mut out = reserved(len)?;
    out.resize(len, value);
    Ok(out)
}
fn mixed(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}
fn fingerprint(hash: u64) -> u16 {
    (mixed(hash ^ 0x8267_9c38_d3f4_eaa9) >> 48) as u16
}
fn main_matches(values: &[u16], geometry: Geometry, hash: u64) -> bool {
    geometry
        .positions(hash)
        .into_iter()
        .fold(fingerprint(hash), |value, cell| {
            value ^ values[cell as usize]
        })
        == 0
}

struct Builder {
    hashes: Vec<u64>,
    geometry: Geometry,
    degrees: Vec<u32>,
    offsets: Vec<u32>,
    incidence: Vec<u32>,
    previous: Vec<u32>,
    next: Vec<u32>,
    heads: Vec<u32>,
    state: Vec<u8>,
    order: Vec<Link>,
    values: Vec<u16>,
    minimum: usize,
    abandoned: u32,
    interventions: u32,
}
impl Builder {
    fn new(hashes: Vec<u64>, geometry: Geometry) -> ZorBuildResult<Self> {
        let cells = geometry.cells as usize;
        let mut degrees = zeroed(cells, 0u32)?;
        for &hash in &hashes {
            for cell in geometry.positions(hash) {
                degrees[cell as usize] += 1;
            }
        }
        let maximum = degrees.iter().copied().max().unwrap_or(0);
        let mut offsets = zeroed(cells + 1, 0u32)?;
        // Admission proves ARITY*n fits u32; incidence offsets cannot wrap.
        for i in 0..cells {
            offsets[i + 1] = offsets[i] + degrees[i];
        }
        let mut previous = reserved::<u32>(cells)?;
        previous.extend_from_slice(&offsets[..cells]);
        let mut incidence = zeroed(offsets[cells] as usize, 0u32)?;
        for (key, &hash) in hashes.iter().enumerate() {
            for cell in geometry.positions(hash) {
                let cursor = &mut previous[cell as usize];
                incidence[*cursor as usize] = key as u32;
                *cursor += 1;
            }
        }
        previous.fill(NONE);
        let mut result = Self {
            state: zeroed(hashes.len(), 1u8)?,
            order: reserved(hashes.len())?,
            values: zeroed(cells, 0u16)?,
            next: zeroed(cells, NONE)?,
            heads: zeroed(maximum as usize + 1, NONE)?,
            minimum: 1,
            abandoned: 0,
            interventions: 0,
            hashes,
            geometry,
            degrees,
            offsets,
            incidence,
            previous,
        };
        for vertex in 0..cells {
            if result.degrees[vertex] > 0 {
                result.add_vertex(vertex as u32);
            }
        }
        Ok(result)
    }
    fn add_vertex(&mut self, vertex: u32) {
        let at = vertex as usize;
        let degree = self.degrees[at] as usize;
        let old = self.heads[degree];
        self.next[at] = old;
        self.previous[at] = NONE;
        if old != NONE {
            self.previous[old as usize] = vertex;
        }
        self.heads[degree] = vertex;
    }
    fn decrement(&mut self, vertex: u32) {
        let at = vertex as usize;
        let degree = self.degrees[at] as usize;
        let previous = self.previous[at];
        let next = self.next[at];
        if previous == NONE {
            self.heads[degree] = next;
        } else {
            self.next[previous as usize] = next;
        }
        if next != NONE {
            self.previous[next as usize] = previous;
        }
        self.degrees[at] -= 1;
        if degree > 1 {
            self.add_vertex(vertex);
            self.minimum = self.minimum.min(degree - 1);
        }
    }
    fn remove_key(&mut self, key: u32, abandon: bool) {
        self.state[key as usize] = if abandon { 2 } else { 0 };
        if abandon {
            self.abandoned += 1;
        }
        for vertex in self.geometry.positions(self.hashes[key as usize]) {
            self.decrement(vertex);
        }
    }
    fn peel(&mut self) {
        let mut remaining = self.hashes.len();
        while remaining > 0 {
            while self.minimum < self.heads.len() && self.heads[self.minimum] == NONE {
                self.minimum += 1;
            }
            let vertex = self.heads[self.minimum];
            let begin = self.offsets[vertex as usize] as usize;
            let end = self.offsets[vertex as usize + 1] as usize;
            let keep = (begin..end)
                .map(|at| self.incidence[at])
                .find(|&key| self.state[key as usize] == 1)
                .expect("active ZOR incidence");
            if self.minimum > 1 {
                self.interventions += 1;
                for at in begin..end {
                    let key = self.incidence[at];
                    if key != keep && self.state[key as usize] == 1 {
                        self.remove_key(key, true);
                        remaining -= 1;
                    }
                }
            }
            self.order.push(Link {
                key: keep,
                pivot: vertex,
            });
            self.remove_key(keep, false);
            remaining -= 1;
        }
    }
    fn assign(&mut self) {
        for link in self.order.iter().rev() {
            let hash = self.hashes[link.key as usize];
            let mut value = fingerprint(hash);
            for vertex in self.geometry.positions(hash) {
                if vertex != link.pivot {
                    value ^= self.values[vertex as usize];
                }
            }
            self.values[link.pivot as usize] = value;
        }
    }
}

#[cfg(test)]
#[path = "zor_tests.rs"]
mod tests;
