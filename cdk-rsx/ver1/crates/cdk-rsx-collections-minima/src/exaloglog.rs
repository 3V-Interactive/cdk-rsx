//! Dense ExaLogLog (Ertl, EDBT 2025), the paper's (t=2,d=24) configuration.
//!
//! A LE u32 register holds the maximum update in its upper eight bits and the
//! occurrence bitmap of the 24 preceding updates below it. Hashes use the
//! paper's three-way split: two low bits refine the update, P following bits
//! address the register, and the leading zeros of the remaining bits select
//! its group. Observe implements Algorithm 2, union Algorithm 5, and estimation
//! Algorithm 3 / equation (15)'s maximum likelihood. This is not HLL relabeled.
//!
//! This first dense version has no sparse mode, precision reduction, martingale
//! estimate or optional finite-M bias correction. In particular, it makes no
//! claim of smaller IC cost: any allocated sketch owns a full aligned 64 KiB
//! block, regardless of payload. Observations borrow the caller's workspace and
//! access four register bytes. Estimation scans active register spans, with 65 small
//! coefficient counters on the stack. See `exaloglog_provenance.md`.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("exaloglog.rs");

use crate::hash::{XXH64_POLICY, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const D: u32 = 24;
const T: u8 = 2;
const HISTORY_MASK: u32 = (1 << D) - 1;
pub const EXALOGLOG_MAX_BATCH: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExaLogLogStatus {
    Estimated,
    HashSpaceSaturated,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExaLogLogEstimate {
    pub estimate: f64,
    pub zero_registers: u32,
    pub saturated_registers: u32,
    pub status: ExaLogLogStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExaLogLogMerge {
    pub registers_changed: u32,
    pub pages_read: u32,
    pub pages_written: u32,
}

/// Reusable transient grouping scratch, one entry per admitted observation.
/// Its fields confer no retained authority and are overwritten before use.
#[derive(Clone, Copy, Debug, Default)]
pub struct ExaLogLogBatchEntry {
    index: u16,
    update: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExaLogLogBatch {
    pub observations: u32,
    /// Distinct registers whose final value differs from the pre-batch value.
    pub registers_changed: u32,
    pub pages_read: u32,
    pub pages_written: u32,
}

/// Move-only rooted descriptor. P in 4..=14 selects 16..=16384 registers;
/// every allocated configuration owns one whole 64 KiB physical stable block.
///
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, exaloglog::ExaLogLog};
/// use cdk_rsx_platform::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = ExaLogLog::<u64, 15>::new(&mut arena, 0);
/// ```
#[repr(C)]
pub struct ExaLogLog<K: FixedKey, const P: u8 = 10> {
    collection: Collection,
    seed: u64,
    key: PhantomData<fn() -> K>,
}
// SAFETY: Collection is retained authority and owned blocks; other fields are
// inline/non-owning. There is no retained provider, buffer or ordinary Vec.
unsafe impl<K: FixedKey, const P: u8> NyxusData for ExaLogLog<K, P> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, const P: u8> ExaLogLog<K, P> {
    pub const REGISTER_COUNT: usize = {
        assert!(P >= 4 && P <= 14, "ExaLogLog precision must be in 4..=14");
        1 << P
    };
    pub const PAYLOAD_BYTES: usize = Self::REGISTER_COUNT * 4;
    pub const PAGE_COUNT: usize = Self::PAYLOAD_BYTES.div_ceil(NODE_BYTES);
    pub const MAX_UPDATE: u32 = (65 - P as u32 - T as u32) << T;
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaExaLogLog/t2d24/Dense/MaximumLikelihood/v1",
        &["LE-u32/t2/d24/XXH64/low2-update,nextP-index,high-NLZ/zero-sentinel"],
        &[
            SOURCE_POLICY,
            K::CONTRACT,
            XXH64_POLICY,
            crate::MINIMA_POLICY,
            crate::width_contract("exaloglog-registers", Self::REGISTER_COUNT, &[]),
        ],
    );
    pub fn new(storage: &mut dyn Storage, seed: u64) -> Result<Self> {
        const {
            assert!(P >= 4 && P <= 14, "ExaLogLog precision must be in 4..=14");
            assert!(K::WIDTH <= NODE_BYTES, "ExaLogLog key exceeds workspace");
        }
        Ok(Self {
            collection: Collection::new(storage)?,
            seed,
            key: PhantomData,
        })
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub fn allocated_blocks(&self) -> usize {
        self.collection.block_count()
    }

    pub fn observe(
        &mut self,
        storage: &mut dyn Storage,
        key: &K,
        workspace: &mut Workspace<'_>,
    ) -> Result<bool> {
        self.collection.validate(storage)?;
        let (index, update) = Self::split_hash(hash_key(key, self.seed, workspace));
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        let at = index as u64 * 4;
        let bytes = &mut workspace.bytes_mut()[..4];
        self.collection
            .read_at(storage, at, bytes)
            .expect("ExaLogLog admitted register read");
        let old = u32::from_le_bytes((&*bytes).try_into().unwrap());
        assert!(Self::valid_register(old), "corrupt ExaLogLog register");
        let new = update_register(old, update);
        if new == old {
            return Ok(false);
        }
        self.collection
            .write_at(storage, at, &new.to_le_bytes())
            .expect("ExaLogLog admitted register write");
        Ok(true)
    }

    /// Apply at most 4096 observations using caller-owned grouping scratch.
    /// Hash/split and Algorithm 2 are unchanged. Every touched node is fetched
    /// once in its minimum bounding span, then at most one changed span is
    /// written. Equal-index observations commute as the same event-set union;
    /// statistics count final register changes, not intermediate scalar changes.
    pub fn observe_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        scratch: &mut [ExaLogLogBatchEntry],
        workspace: &mut Workspace<'_>,
    ) -> Result<ExaLogLogBatch> {
        if keys.len() > EXALOGLOG_MAX_BATCH || scratch.len() < keys.len() {
            return Err(Error::Capacity);
        }
        self.collection.validate(storage)?;
        let mut stats = ExaLogLogBatch {
            observations: keys.len() as u32,
            ..ExaLogLogBatch::default()
        };
        if keys.is_empty() {
            return Ok(stats);
        }
        let scratch = &mut scratch[..keys.len()];
        for (entry, key) in scratch.iter_mut().zip(keys) {
            let (index, update) = Self::split_hash(hash_key(key, self.seed, workspace));
            entry.index = index as u16;
            entry.update = update as u8;
        }
        scratch.sort_unstable_by_key(|entry| entry.index);
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)
            .expect("ExaLogLog admitted batch allocation");
        let mut cursor = 0;
        while cursor < scratch.len() {
            let first = scratch[cursor].index as usize;
            let page = first / (NODE_BYTES / 4);
            let mut end = cursor + 1;
            while end < scratch.len() && scratch[end].index as usize / (NODE_BYTES / 4) == page {
                end += 1;
            }
            let span = (scratch[end - 1].index as usize - first + 1) * 4;
            self.collection
                .read_at(
                    storage,
                    first as u64 * 4,
                    &mut workspace.bytes_mut()[..span],
                )
                .expect("ExaLogLog admitted batch read");
            stats.pages_read += 1;
            let mut first_changed = span;
            let mut changed_end = 0;
            while cursor < end {
                let index = scratch[cursor].index;
                let at = (index as usize - first) * 4;
                let bytes = &mut workspace.bytes_mut()[at..at + 4];
                let old = u32::from_le_bytes((&*bytes).try_into().unwrap());
                assert!(Self::valid_register(old), "corrupt ExaLogLog register");
                let mut new = old;
                while cursor < end && scratch[cursor].index == index {
                    new = update_register(new, u32::from(scratch[cursor].update));
                    cursor += 1;
                }
                if new != old {
                    bytes.copy_from_slice(&new.to_le_bytes());
                    first_changed = first_changed.min(at);
                    changed_end = at + 4;
                    stats.registers_changed += 1;
                }
            }
            if changed_end != 0 {
                self.collection
                    .write_at(
                        storage,
                        first as u64 * 4 + first_changed as u64,
                        &workspace.bytes()[first_changed..changed_end],
                    )
                    .expect("ExaLogLog admitted batch write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    /// Scan once to form the paper's exact integer alpha' and beta
    /// coefficients. A bounded log-space solve maximizes equation (15).
    pub fn estimate(
        &self,
        storage: &dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<ExaLogLogEstimate> {
        self.collection.validate(storage)?;
        let mut coefficients = Coefficients::default();
        let mut zero = 0;
        let mut saturated = 0;
        if self.allocated_blocks() == 0 {
            zero = Self::REGISTER_COUNT as u32;
        } else {
            for page in 0..Self::PAGE_COUNT {
                let used = (Self::REGISTER_COUNT - page * (NODE_BYTES / 4)).min(NODE_BYTES / 4);
                self.collection.read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used * 4],
                )?;
                for encoded in workspace.bytes()[..used * 4].chunks_exact(4) {
                    let register = u32::from_le_bytes(encoded.try_into().unwrap());
                    if !Self::valid_register(register) {
                        return Err(Error::Corrupt("ExaLogLog register"));
                    }
                    zero += u32::from(register == 0);
                    saturated += u32::from(register == (Self::MAX_UPDATE << D) | HISTORY_MASK);
                    Self::add_coefficients(register, &mut coefficients);
                }
            }
        }
        let (estimate, status) = if zero == Self::REGISTER_COUNT as u32 {
            (0.0, ExaLogLogStatus::Estimated)
        } else if coefficients.alpha == 0 {
            (f64::INFINITY, ExaLogLogStatus::HashSpaceSaturated)
        } else {
            (Self::solve(&coefficients), ExaLogLogStatus::Estimated)
        };
        Ok(ExaLogLogEstimate {
            estimate,
            zero_registers: zero,
            saturated_registers: saturated,
            status,
        })
    }

    /// Paper Algorithm 5's aligned history union, not numeric maximum. Checks
    /// all merge configuration and authorities before allocation / writes.
    pub fn merge<Q: FixedKey, const R: u8>(
        &mut self,
        storage: &mut dyn Storage,
        other: &ExaLogLog<Q, R>,
        other_workspace: &mut Workspace<'_>,
        workspace: &mut Workspace<'_>,
    ) -> Result<ExaLogLogMerge> {
        if Self::CONTRACT != ExaLogLog::<Q, R>::CONTRACT || self.seed != other.seed {
            return Err(Error::InvalidInput(
                "incompatible ExaLogLog contract or seed",
            ));
        }
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        let mut stats = ExaLogLogMerge::default();
        if other.allocated_blocks() == 0 {
            return Ok(stats);
        }
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        for page in 0..Self::PAGE_COUNT {
            self.collection
                .read_node(storage, page as u64, workspace)
                .expect("ExaLogLog admitted merge destination read");
            let source = other
                .collection
                .read_node(storage, page as u64, other_workspace)
                .expect("ExaLogLog admitted merge source read");
            stats.pages_read += 2;
            let used = (Self::REGISTER_COUNT - page * (NODE_BYTES / 4)).min(NODE_BYTES / 4);
            let mut changed = false;
            for (destination, source) in workspace.bytes_mut()[..used * 4]
                .chunks_exact_mut(4)
                .zip(source[..used * 4].chunks_exact(4))
            {
                let old = u32::from_le_bytes((&*destination).try_into().unwrap());
                let from = u32::from_le_bytes(source.try_into().unwrap());
                assert!(
                    Self::valid_register(old) && Self::valid_register(from),
                    "corrupt ExaLogLog register"
                );
                let merged = merge_register(old, from);
                if merged != old {
                    destination.copy_from_slice(&merged.to_le_bytes());
                    changed = true;
                    stats.registers_changed += 1;
                }
            }
            if changed {
                self.collection
                    .write_node(storage, page as u64, workspace.bytes())
                    .expect("ExaLogLog admitted merge write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }
    pub fn clear(&mut self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.truncate_nodes(storage, 0)
    }

    fn split_hash(hash: u64) -> (usize, u32) {
        let lower_mask = (1u64 << (P + T)) - 1;
        let index = ((hash >> T) & ((1 << P) - 1)) as usize;
        let update = ((hash | lower_mask).leading_zeros() << T) + (hash & 3) as u32 + 1;
        (index, update)
    }
    fn valid_register(register: u32) -> bool {
        let u = register >> D;
        if u == 0 {
            return register == 0;
        }
        if u > Self::MAX_UPDATE {
            return false;
        }
        if u <= D {
            // Algorithm 2 carries an implicit initial update-zero sentinel.
            // It has no likelihood contribution; no negative update exists.
            let sentinel = 1u32 << (D - u);
            if register & sentinel == 0 || register & (sentinel - 1) != 0 {
                return false;
            }
        }
        true
    }
    fn phi(update: u32) -> u32 {
        (u32::from(T) + 1 + ((update - 1) >> T)).min(64 - u32::from(P))
    }
    fn add_coefficients(register: u32, out: &mut Coefficients) {
        let bits = 64 - u32::from(P);
        let u = register >> D;
        if u == 0 {
            out.alpha += 1u128 << bits;
            return;
        }
        let j = Self::phi(u);
        let remaining = ((1 - i32::from(T) + j as i32) << T) as u32 - u;
        out.alpha += u128::from(remaining) << (bits - j);
        out.beta[j as usize] += 1;
        let mut k = u.saturating_sub(D).max(1);
        while k < u {
            // t=2 gives four consecutive updates the same probability.
            // Count their observed/unobserved history bits together. Integer
            // coefficient addition is exact, including the capped last group;
            // the likelihood and its floating-point evaluation are unchanged.
            let j = Self::phi(k);
            let width = (4 - ((k - 1) & 3)).min(u - k);
            let present = ((register >> (D + k - u)) & ((1 << width) - 1)).count_ones();
            out.alpha += u128::from(width - present) << (bits - j);
            out.beta[j as usize] += present;
            k += width;
        }
    }
    fn solve(coefficients: &Coefficients) -> f64 {
        let alpha = coefficients.alpha as f64 / 2.0f64.powi(64 - i32::from(P));
        let first = (3..65).find(|&at| coefficients.beta[at] != 0).unwrap_or(65);
        let end = (first..65)
            .rev()
            .find(|&at| coefficients.beta[at] != 0)
            .map_or(first, |at| at + 1);
        let first_probability = 2.0f64.powi(-(first as i32));
        let (mut low, mut high) = (-128.0f64, 128.0f64);
        for _ in 0..100 {
            let mid = (low + high) * 0.5;
            if mid == low || mid == high {
                break;
            }
            let rate = 2.0f64.powf(mid);
            let mut score = -rate * alpha;
            let mut probability = first_probability;
            for &count in &coefficients.beta[first..end] {
                if count != 0 {
                    let z = rate * probability;
                    score += f64::from(count) * z / z.exp_m1();
                }
                probability *= 0.5;
            }
            if score > 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        Self::REGISTER_COUNT as f64 * 2.0f64.powf((low + high) * 0.5)
    }
}

struct Coefficients {
    alpha: u128,
    beta: [u32; 65],
}
impl Default for Coefficients {
    fn default() -> Self {
        Self {
            alpha: 0,
            beta: [0; 65],
        }
    }
}

fn update_register(register: u32, update: u32) -> u32 {
    let maximum = register >> D;
    match update.cmp(&maximum) {
        core::cmp::Ordering::Greater => {
            let distance = update - maximum;
            let history = if distance <= D {
                ((1 << D) | (register & HISTORY_MASK)) >> distance
            } else {
                0
            };
            (update << D) | history
        }
        core::cmp::Ordering::Less if maximum - update <= D => {
            register | (1 << (D - (maximum - update)))
        }
        _ => register,
    }
}

fn merge_register(a: u32, b: u32) -> u32 {
    let (high, low) = if a >> D >= b >> D { (a, b) } else { (b, a) };
    let high_max = high >> D;
    let low_max = low >> D;
    if high_max == low_max || low_max == 0 {
        return a | b;
    }
    let distance = high_max - low_max;
    high | if distance <= D {
        ((1 << D) | (low & HISTORY_MASK)) >> distance
    } else {
        0
    }
}

#[cfg(test)]
#[path = "exaloglog_tests.rs"]
mod tests;
