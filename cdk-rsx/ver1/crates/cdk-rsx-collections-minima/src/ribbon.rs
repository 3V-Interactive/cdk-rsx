// SPDX-License-Identifier: Apache-2.0
//! Standard Ribbon static retrieval with a 64-bit contiguous coefficient band.
//!
//! Implements Algorithms 1–3 of Dietzfelbinger, Dillinger, Hübschle, Sanders and
//! Walzer, *Ribbon: Fast Succinct Static Retrieval and Approximate Membership*,
//! JACM 73(1), February 2026, DOI 10.1145/3785417:
//! <https://publikationen.bibliothek.kit.edu/1000191446/177619178>.
//! The Apache-2.0 BuRR reference was reviewed at revision
//! `2ba071ab728f77d1cebbd14d1f0b9381575730ab`:
//! <https://github.com/lorenzhs/BuRR>. Its authors are Lorenz Hübschle-Schneider
//! and Facebook, Inc. This implementation is written from the paper; it does
//! not port BuRR's bump thresholds, multilevel construction or compression.
//!
//! Every key selects **one contiguous band** of 64 random coefficients. An
//! incremental banded Gaussian elimination followed by back substitution solves
//! the assigned byte strings exactly. This is Standard Ribbon, not an XOR3 map,
//! a membership filter, or the succinct bumped variant BuRR. Nonmembers return
//! arbitrary bytes; use a separate exact membership index when required.
//!
//! Values have 1–64 bytes, fixed at compilation. Unused rows are zero. Two
//! domain-separated, saved-seed XXH64 hashes select the start and coefficients
//! (the lowest coefficient is forced to one). This intentionally differs from
//! the reference hash and interleaved layout. Rows never straddle 4 KiB nodes;
//! node-tail padding and the mandatory whole-block allocation are extra space.
//! Queries fetch one minimum bounding span per touched node, at most two nodes.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("ribbon.rs");

use crate::hash::{XXH64_POLICY, Xxh64Word, xxh64};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const BAND: u32 = 64;
const COEFFICIENT_DOMAIN: u64 = 0xc1a4_32fe_77b8_09d5;

/// Include this policy and the concrete `CONTRACT` in the owner's admission.
pub const RIBBON_POLICY: [u8; 32] = crate::contract(
    "MinimaStandardRibbon/band64/xxh64-two-domains/byte-rows/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY, XXH64_POLICY],
);

#[derive(Clone, Copy, Debug)]
pub struct RibbonBuildConfig {
    pub max_entries: usize,
    pub max_rows: u32,
    pub max_attempts: u16,
    /// Extra vector backing, `rows * (8 + VALUE_BYTES)`. Excludes the consumed
    /// input Vec, allocator bookkeeping, node workspace and fixed stack.
    pub max_work_bytes: usize,
    /// Total occupied-pivot eliminations across all attempts. Other work is
    /// bounded by admitted entries, rows, attempts, the band and value width.
    pub max_reductions: u64,
    /// Paper epsilon in thousandths: rows = ceil(n/(1-epsilon)) + 63.
    /// Must be in 1..1000; construction may still exhaust its finite retries.
    pub slack_per_mille: u16,
    /// Initial SplitMix64 counter. The successful derived seed is persisted.
    pub seed: u64,
}
impl Default for RibbonBuildConfig {
    fn default() -> Self {
        Self {
            max_entries: 1_048_576,
            max_rows: 2_097_152,
            max_attempts: 16,
            max_work_bytes: 160 * 1024 * 1024,
            max_reductions: 128 * 1024 * 1024,
            slack_per_mille: 125,
            seed: 0x6d69_6e69_7269_6262,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RibbonBuildError {
    InvalidConfig,
    Capacity,
    WorkLimit,
    DuplicateKey,
    AttemptsExhausted { attempts: u16 },
    Storage(Error),
}
impl From<Error> for RibbonBuildError {
    fn from(error: Error) -> Self {
        Self::Storage(error)
    }
}
impl core::fmt::Display for RibbonBuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RibbonBuildError {}
pub type RibbonBuildResult<T> = core::result::Result<T, RibbonBuildError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RibbonBuildStats {
    pub entries: u64,
    pub rows: u32,
    pub attempts: u16,
    pub reductions: u64,
    pub work_bytes: usize,
}

/// Move-only retained descriptor. No original keys, values, builder, provider
/// or workspace are retained. Payload rows live in exclusive stable blocks.
#[repr(C)]
pub struct FrozenRibbon<K: FixedKey, const VALUE_BYTES: usize> {
    collection: Collection,
    entries: u64,
    seed: u64,
    reductions: u64,
    rows: u32,
    attempts: u16,
    key: PhantomData<fn() -> K>,
}
// SAFETY: Collection owns retained authority metadata; all other fields are
// inline integers or a zero-size marker. K and transient vectors are not saved.
unsafe impl<K: FixedKey, const V: usize> NyxusData for FrozenRibbon<K, V> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, const V: usize> FrozenRibbon<K, V> {
    const ROWS_PER_NODE: usize = NODE_BYTES / V;
    const GEOMETRY: () = {
        assert!(K::WIDTH <= NODE_BYTES, "Ribbon key exceeds workspace");
        assert!(V >= 1 && V <= 64, "Ribbon values require 1..=64 bytes");
    };
    pub const CONTRACT: [u8; 32] = {
        let () = Self::GEOMETRY;
        crate::width_contract(
            "MinimaFrozenRibbon/FixedKey/byte-value/v1",
            V,
            &[RIBBON_POLICY, K::CONTRACT],
        )
    };

    /// Build and independently verify every original key before stable writes.
    /// Duplicate keys reject, even when their assigned values are equal.
    /// Expected rejection never changes any previously published collection.
    /// After stable writes begin, backend faults trap and rely on IC rollback.
    pub fn build(
        storage: &mut dyn Storage,
        mut entries: Vec<(K, [u8; V])>,
        config: RibbonBuildConfig,
        workspace: &mut Workspace,
    ) -> RibbonBuildResult<Self> {
        let () = Self::GEOMETRY;
        if config.max_attempts == 0 || !(1..1000).contains(&config.slack_per_mille) {
            return Err(RibbonBuildError::InvalidConfig);
        }
        if entries.len() > config.max_entries || entries.len() > u32::MAX as usize {
            return Err(RibbonBuildError::Capacity);
        }
        let rows = row_count(entries.len(), config.slack_per_mille)?;
        if rows > config.max_rows {
            return Err(RibbonBuildError::Capacity);
        }
        let work_bytes = work_bytes::<V>(rows)?;
        if work_bytes > config.max_work_bytes {
            return Err(RibbonBuildError::WorkLimit);
        }
        entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        if entries.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(RibbonBuildError::DuplicateKey);
        }
        let mut coefficients = zeroed(rows as usize, 0u64)?;
        let mut values = zeroed(rows as usize, [0u8; V])?;
        let mut counter = config.seed;
        let mut reductions = 0;
        let mut successful = None;
        for attempt in 1..=config.max_attempts {
            if entries.is_empty() {
                successful = Some((config.seed, 0));
                break;
            }
            let seed = next_seed(&mut counter);
            // The fallibly admitted scratch starts zeroed. Only a retry has
            // prior elimination state that must be cleared.
            if attempt > 1 {
                coefficients.fill(0);
                values.fill([0; V]);
            }
            let mut consistent = true;
            for (key, value) in &entries {
                let (start, coefficient) = equation(key, seed, rows, workspace);
                if !insert(
                    &mut coefficients,
                    &mut values,
                    start as usize,
                    coefficient,
                    *value,
                    &mut reductions,
                    config.max_reductions,
                )? {
                    consistent = false;
                    break;
                }
            }
            if !consistent {
                continue;
            }
            back_substitute(&coefficients, &mut values);
            // Re-encode the original keys independently of the inserted rows
            // and verify their complete assigned values, including all bits.
            for (key, expected) in &entries {
                let (start, coefficient) = equation(key, seed, rows, workspace);
                assert_eq!(
                    retrieve_rows(&values, start as usize, coefficient),
                    *expected,
                    "Ribbon construction verification failed"
                );
            }
            successful = Some((seed, attempt));
            break;
        }
        let (seed, attempts) = successful.ok_or(RibbonBuildError::AttemptsExhausted {
            attempts: config.max_attempts,
        })?;
        let mut collection = Collection::new(storage)?;
        collection.ensure_nodes(storage, (rows as u64).div_ceil(Self::ROWS_PER_NODE as u64))?;
        if NODE_BYTES.is_multiple_of(V) {
            // Rows are already their encoded bytes. The contiguous case needs
            // only one provider commit per physical block, with no node copy.
            collection
                .write_at(storage, 0, values.as_flattened())
                .unwrap_or_else(|error| panic!("Ribbon stable write failed: {error}"));
        } else {
            // Nondividing widths retain the original zero gap at every node.
            for (page, chunk) in values.chunks(Self::ROWS_PER_NODE).enumerate() {
                collection
                    .write_at(
                        storage,
                        page as u64 * NODE_BYTES as u64,
                        chunk.as_flattened(),
                    )
                    .unwrap_or_else(|error| panic!("Ribbon stable write failed: {error}"));
            }
        }
        Ok(Self {
            collection,
            entries: entries.len() as u64,
            seed,
            reductions,
            rows,
            attempts,
            key: PhantomData,
        })
    }

    /// Move-publish a verified replacement. Peak space includes both owners.
    pub fn replace(
        &mut self,
        storage: &mut dyn Storage,
        entries: Vec<(K, [u8; V])>,
        config: RibbonBuildConfig,
        workspace: &mut Workspace,
    ) -> RibbonBuildResult<()> {
        self.collection.validate(storage)?;
        *self = Self::build(storage, entries, config, workspace)?;
        Ok(())
    }

    /// Exact assigned bytes for an admitted key; arbitrary bytes for any other
    /// key. An empty retrieval returns zero bytes. This never tests membership.
    /// No allocation/cache/header fetch; at most two bounded node spans.
    pub fn retrieve(
        &self,
        storage: &dyn Storage,
        key: &K,
        workspace: &mut Workspace,
    ) -> Result<[u8; V]> {
        let () = Self::GEOMETRY;
        if self.entries == 0 {
            self.collection.validate(storage)?;
            return Ok([0; V]);
        }
        let (start, mut coefficient) = equation(key, self.seed, self.rows, workspace);
        let mut result = [0; V];
        while coefficient != 0 {
            let low = start as usize + coefficient.trailing_zeros() as usize;
            let page = low / Self::ROWS_PER_NODE;
            let page_end = ((page + 1) * Self::ROWS_PER_NODE).min(start as usize + BAND as usize);
            let bits = page_end - start as usize;
            let on_page = if bits >= 64 {
                coefficient
            } else {
                coefficient & ((1u64 << bits) - 1)
            };
            let high = start as usize + (63 - on_page.leading_zeros()) as usize;
            let offset = page as u64 * NODE_BYTES as u64 + (low % Self::ROWS_PER_NODE * V) as u64;
            let bytes = &mut workspace.bytes_mut()[..(high - low + 1) * V];
            self.collection.read_at(storage, offset, bytes)?;
            let mut selected = on_page;
            while selected != 0 {
                let row = start as usize + selected.trailing_zeros() as usize;
                for (out, byte) in result
                    .iter_mut()
                    .zip(&bytes[(row - low) * V..(row - low + 1) * V])
                {
                    *out ^= byte;
                }
                selected &= selected - 1;
            }
            coefficient ^= on_page;
        }
        Ok(result)
    }

    pub const fn len(&self) -> u64 {
        self.entries
    }
    pub const fn is_empty(&self) -> bool {
        self.entries == 0
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }
    /// Useful solution bytes, excluding node padding and whole-block rounding.
    pub const fn solution_bytes(&self) -> u64 {
        self.rows as u64 * V as u64
    }
    pub fn stats(&self) -> RibbonBuildStats {
        RibbonBuildStats {
            entries: self.entries,
            rows: self.rows,
            attempts: self.attempts,
            reductions: self.reductions,
            work_bytes: work_bytes::<V>(self.rows).expect("admitted Ribbon work size"),
        }
    }
}

fn row_count(entries: usize, slack: u16) -> RibbonBuildResult<u32> {
    if entries == 0 {
        return Ok(0);
    }
    let starts = (entries as u64 * 1000).div_ceil(u64::from(1000 - slack));
    u32::try_from(starts + u64::from(BAND - 1)).map_err(|_| RibbonBuildError::Capacity)
}
fn work_bytes<const V: usize>(rows: u32) -> RibbonBuildResult<usize> {
    (rows as usize)
        .checked_mul(8 + V)
        .ok_or(RibbonBuildError::WorkLimit)
}
fn zeroed<T: Copy>(len: usize, value: T) -> RibbonBuildResult<Vec<T>> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(len)
        .map_err(|_| RibbonBuildError::WorkLimit)?;
    result.resize(len, value);
    Ok(result)
}
fn equation<K: FixedKey>(key: &K, seed: u64, rows: u32, workspace: &mut Workspace) -> (u32, u64) {
    let encoded = &mut workspace.bytes_mut()[..K::WIDTH];
    key.encode(encoded);
    let (position, coefficient) = if K::WIDTH == 8 {
        // The exact same encoded lane feeds both domain-separated hashes.
        let hash = Xxh64Word::new(u64::from_le_bytes((&*encoded).try_into().unwrap()));
        (hash.hash(seed), hash.hash(seed ^ COEFFICIENT_DOMAIN) | 1)
    } else {
        (
            xxh64(encoded, seed),
            xxh64(encoded, seed ^ COEFFICIENT_DOMAIN) | 1,
        )
    };
    let starts = rows - BAND + 1;
    let start = ((u128::from(position) * u128::from(starts)) >> 64) as u32;
    (start, coefficient)
}
fn next_seed(counter: &mut u64) -> u64 {
    *counter = counter.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut value = *counter;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
fn insert<const V: usize>(
    coefficients: &mut [u64],
    values: &mut [[u8; V]],
    mut start: usize,
    mut coefficient: u64,
    mut value: [u8; V],
    reductions: &mut u64,
    max_reductions: u64,
) -> RibbonBuildResult<bool> {
    loop {
        if coefficients[start] == 0 {
            coefficients[start] = coefficient;
            values[start] = value;
            return Ok(true);
        }
        if *reductions == max_reductions {
            return Err(RibbonBuildError::WorkLimit);
        }
        *reductions += 1;
        coefficient ^= coefficients[start];
        for (out, byte) in value.iter_mut().zip(values[start]) {
            *out ^= byte;
        }
        if coefficient == 0 {
            return Ok(value.iter().all(|&byte| byte == 0));
        }
        let shift = coefficient.trailing_zeros();
        start += shift as usize;
        coefficient >>= shift;
    }
}
fn back_substitute<const V: usize>(coefficients: &[u64], values: &mut [[u8; V]]) {
    for start in (0..values.len()).rev() {
        if coefficients[start] == 0 {
            continue;
        }
        let mut coefficient = coefficients[start] & !1;
        let mut value = values[start];
        while coefficient != 0 {
            let row = start + coefficient.trailing_zeros() as usize;
            for (out, byte) in value.iter_mut().zip(values[row]) {
                *out ^= byte;
            }
            coefficient &= coefficient - 1;
        }
        values[start] = value;
    }
}
fn retrieve_rows<const V: usize>(
    values: &[[u8; V]],
    start: usize,
    mut coefficient: u64,
) -> [u8; V] {
    let mut result = [0; V];
    while coefficient != 0 {
        let row = start + coefficient.trailing_zeros() as usize;
        for (out, byte) in result.iter_mut().zip(values[row]) {
            *out ^= byte;
        }
        coefficient &= coefficient - 1;
    }
    result
}

#[cfg(test)]
#[path = "ribbon_tests.rs"]
mod tests;
