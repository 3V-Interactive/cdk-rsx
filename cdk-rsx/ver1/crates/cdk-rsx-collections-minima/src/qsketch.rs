//! QSketch weighted distinct cardinality (Qi et al., KDD 2024).
//!
//! Each distinct key has one immutable positive weight supplied by a pure
//! `ImmutableWeight` rule. Repeated keys do not accumulate weight. This is not a
//! balance, frequency, signed-update or deletion sketch. Registers implement
//! equations (5)-(6): max floor(-log2(Exp(weight))), clamped to -127..=127.
//! Their byte encoding is rank+127; zero-filled payloads represent -127.
//!
//! This first implementation directly generates the independent variables in
//! O(M) time instead of the ordered-update acceleration. Estimation solves the
//! paper's *truncated* maximum likelihood with bounded bisection and a 255-entry
//! transient histogram. It does not implement QSketch-Dyn. All nonempty payloads
//! have the same one-block 64 KiB physical floor as other Minima collections.
//! See `qsketch_provenance.md` for algorithm and licensing details.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("qsketch.rs");

use crate::hash::{XXH64_POLICY, Xxh64Pair, Xxh64Word, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

/// An immutable mathematical weight function of canonical key identity.
/// Implementations must be pure and return the same finite positive value for
/// equal keys throughout their lifetime, including upgrades and across merge
/// participants. Pin the complete implementation / configuration in CONTRACT.
/// There is deliberately no per-observation mutable weight argument.
pub trait ImmutableWeight<K: FixedKey>: 'static {
    const CONTRACT: [u8; 32];
    fn weight(key: &K) -> f64;
}

/// Unit weights give ordinary distinct cardinality through QSketch's estimator.
pub struct UnitWeight;
impl<K: FixedKey> ImmutableWeight<K> for UnitWeight {
    const CONTRACT: [u8; 32] = crate::contract(
        "QSketchUnitWeight/v1",
        &["one"],
        &[SOURCE_POLICY, crate::MINIMA_POLICY],
    );
    fn weight(_: &K) -> f64 {
        1.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QSketchStatus {
    Estimated,
    /// A populated sketch whose registers are all at the lower endpoint cannot
    /// distinguish zero from a positive weight below its representable range.
    BelowRegisterRange,
    AboveRegisterRange,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QSketchEstimate {
    pub estimate: f64,
    pub lower_registers: u32,
    pub upper_registers: u32,
    pub status: QSketchStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QSketchUpdate {
    pub registers_increased: u32,
    pub pages_read: u32,
    pub pages_written: u32,
}

pub const QSKETCH_MAX_BATCH: usize = 4096;

/// Reusable per-key preparation. All fields are overwritten before use; no
/// exact-key inventory or persistent cache is maintained by the sketch.
pub struct QSketchBatchEntry {
    hashes: Xxh64Pair,
    weight: f64,
    log_weight: f64,
}
impl Default for QSketchBatchEntry {
    fn default() -> Self {
        Self {
            hashes: Xxh64Pair::new(0, 0),
            weight: 1.0,
            log_weight: 0.0,
        }
    }
}

/// Retained descriptor with one byte per register, no ordinary allocator field.
///
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, qsketch::QSketch};
/// use cdk_rsx_platform::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = QSketch::<u64, 65537>::new(&mut arena, 0);
/// ```
#[repr(C)]
pub struct QSketch<K: FixedKey, const M: usize = 1024, W: ImmutableWeight<K> = UnitWeight> {
    collection: Collection,
    seed: u64,
    key: PhantomData<fn() -> (K, W)>,
}
// SAFETY: only Collection and an integer are retained; neither K nor W exists
// in the descriptor. No provider or borrowed workspace is persisted.
unsafe impl<K: FixedKey, const M: usize, W: ImmutableWeight<K>> NyxusData for QSketch<K, M, W> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, const M: usize, W: ImmutableWeight<K>> QSketch<K, M, W> {
    pub const REGISTER_COUNT: usize = {
        assert!(M >= 16 && M <= 65_536, "QSketch M must be in 16..=65536");
        M
    };
    pub const PAGE_COUNT: usize = Self::REGISTER_COUNT.div_ceil(NODE_BYTES);
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaQSketch/QuantizedIndependentExponential/TruncatedML/v1",
        &["byte=rank+127;rank=-127..127;255-invalid;max-merge;52-bit-midpoint"],
        &[
            SOURCE_POLICY,
            K::CONTRACT,
            W::CONTRACT,
            XXH64_POLICY,
            crate::MINIMA_POLICY,
            crate::width_contract("qsketch-registers", Self::REGISTER_COUNT, &[]),
        ],
    );
    pub fn new(storage: &mut dyn Storage, seed: u64) -> Result<Self> {
        const {
            assert!(M >= 16 && M <= 65_536, "QSketch M must be in 16..=65536");
            assert!(K::WIDTH <= NODE_BYTES, "QSketch key exceeds workspace");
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
    ) -> Result<QSketchUpdate> {
        let weight = W::weight(key);
        if !weight.is_finite() || weight <= 0.0 {
            return Err(Error::InvalidInput(
                "QSketch requires finite positive immutable weight",
            ));
        }
        self.collection.validate(storage)?;
        let key_hash = hash_key(key, self.seed, workspace);
        let hashes = Xxh64Pair::new(key_hash, self.seed ^ 0x5153_6b65_7463_6831);
        let log_weight = weight.log2();
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        let mut stats = QSketchUpdate::default();
        for page in 0..Self::PAGE_COUNT {
            let first = page * NODE_BYTES;
            let used = (M - first).min(NODE_BYTES);
            self.collection
                .read_at(storage, first as u64, &mut workspace.bytes_mut()[..used])
                .expect("QSketch admitted observation read");
            stats.pages_read += 1;
            let mut changed = false;
            for (index, old) in workspace.bytes_mut()[..used].iter_mut().enumerate() {
                assert!(*old != 255, "corrupt QSketch register");
                if *old == 254 {
                    continue;
                }
                let hash = hashes.hash((first + index) as u64);
                let uniform = ((hash >> 12) as f64 + 0.5) / 4_503_599_627_370_496.0;
                // Keep one complete rank of rounding slack in both gates.
                let bound = weight * Self::increase_scale(*old);
                if 1.0 - uniform > bound {
                    continue;
                }
                let exponential = -uniform.ln();
                if exponential > bound {
                    continue;
                }
                let rank = Self::rank_exponential(exponential, log_weight);
                if rank > *old {
                    *old = rank;
                    changed = true;
                    stats.registers_increased += 1;
                }
            }
            if changed {
                self.collection
                    .write_at(
                        storage,
                        (page * NODE_BYTES) as u64,
                        &workspace.bytes()[..used],
                    )
                    .expect("QSketch admitted observation write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    /// Preflight at most 4096 immutable weights, then keep each active page
    /// resident across all keys. Register-local key order and exact scalar
    /// ranks are retained: `registers_increased` includes the same intermediate
    /// increases as the scalar loop. Page counts report actual batch traffic.
    pub fn observe_many(
        &mut self,
        storage: &mut dyn Storage,
        keys: &[K],
        scratch: &mut [QSketchBatchEntry],
        workspace: &mut Workspace<'_>,
    ) -> Result<QSketchUpdate> {
        if keys.len() > QSKETCH_MAX_BATCH || scratch.len() < keys.len() {
            return Err(Error::Capacity);
        }
        let scratch = &mut scratch[..keys.len()];
        for (entry, key) in scratch.iter_mut().zip(keys) {
            let weight = W::weight(key);
            if !weight.is_finite() || weight <= 0.0 {
                return Err(Error::InvalidInput(
                    "QSketch requires finite positive immutable weight",
                ));
            }
            let key_hash = hash_key(key, self.seed, workspace);
            *entry = QSketchBatchEntry {
                hashes: Xxh64Pair::new(key_hash, self.seed ^ 0x5153_6b65_7463_6831),
                weight,
                log_weight: weight.log2(),
            };
        }
        self.collection.validate(storage)?;
        let mut stats = QSketchUpdate::default();
        if keys.is_empty() {
            return Ok(stats);
        }
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)
            .expect("QSketch admitted batch allocation");
        for page in 0..Self::PAGE_COUNT {
            let first = page * NODE_BYTES;
            let used = (M - first).min(NODE_BYTES);
            self.collection
                .read_at(storage, first as u64, &mut workspace.bytes_mut()[..used])
                .expect("QSketch admitted batch read");
            stats.pages_read += 1;
            let mut changed = false;
            for (index, old) in workspace.bytes_mut()[..used].iter_mut().enumerate() {
                assert!(*old != 255, "corrupt QSketch register");
                if *old == 254 {
                    continue;
                }
                let index_hash = Xxh64Word::new((first + index) as u64);
                let mut scale = Self::increase_scale(*old);
                for entry in scratch.iter() {
                    let hash = entry.hashes.hash_prepared_second(&index_hash);
                    let uniform = ((hash >> 12) as f64 + 0.5) / 4_503_599_627_370_496.0;
                    let bound = entry.weight * scale;
                    if 1.0 - uniform > bound {
                        continue;
                    }
                    let exponential = -uniform.ln();
                    if exponential > bound {
                        continue;
                    }
                    let rank = Self::rank_exponential(exponential, entry.log_weight);
                    if rank > *old {
                        *old = rank;
                        changed = true;
                        stats.registers_increased += 1;
                        if rank == 254 {
                            break;
                        }
                        scale = Self::increase_scale(rank);
                    }
                }
            }
            if changed {
                self.collection
                    .write_at(storage, first as u64, &workspace.bytes()[..used])
                    .expect("QSketch admitted batch write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }

    pub fn estimate(
        &self,
        storage: &dyn Storage,
        workspace: &mut Workspace<'_>,
    ) -> Result<QSketchEstimate> {
        self.collection.validate(storage)?;
        let mut histogram = [0u32; 255];
        if self.allocated_blocks() == 0 {
            return Ok(QSketchEstimate {
                estimate: 0.0,
                lower_registers: M as u32,
                upper_registers: 0,
                status: QSketchStatus::Estimated,
            });
        }
        for page in 0..Self::PAGE_COUNT {
            let used = (M - page * NODE_BYTES).min(NODE_BYTES);
            self.collection.read_at(
                storage,
                (page * NODE_BYTES) as u64,
                &mut workspace.bytes_mut()[..used],
            )?;
            for &rank in &workspace.bytes()[..used] {
                if rank == 255 {
                    return Err(Error::Corrupt("QSketch register"));
                }
                histogram[usize::from(rank)] += 1;
            }
        }
        Ok(estimate_histogram(&histogram, M as u32))
    }

    /// Register-wise max is exact weighted-set union when both participants use
    /// the same immutable weight rule. Seed/configuration mismatch rejects
    /// before allocation and writes. Workspace is explicitly borrowed last.
    pub fn merge<QK: FixedKey, const N: usize, QW: ImmutableWeight<QK>>(
        &mut self,
        storage: &mut dyn Storage,
        other: &QSketch<QK, N, QW>,
        other_workspace: &mut Workspace<'_>,
        workspace: &mut Workspace<'_>,
    ) -> Result<QSketchUpdate> {
        if Self::CONTRACT != QSketch::<QK, N, QW>::CONTRACT || self.seed != other.seed {
            return Err(Error::InvalidInput("incompatible QSketch contract or seed"));
        }
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        let mut stats = QSketchUpdate::default();
        if other.allocated_blocks() == 0 {
            return Ok(stats);
        }
        self.collection
            .ensure_nodes(storage, Self::PAGE_COUNT as u64)?;
        for page in 0..Self::PAGE_COUNT {
            let used = (M - page * NODE_BYTES).min(NODE_BYTES);
            self.collection
                .read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut workspace.bytes_mut()[..used],
                )
                .expect("QSketch admitted merge destination read");
            other
                .collection
                .read_at(
                    storage,
                    (page * NODE_BYTES) as u64,
                    &mut other_workspace.bytes_mut()[..used],
                )
                .expect("QSketch admitted merge source read");
            let source = other_workspace.bytes();
            stats.pages_read += 2;
            let mut changed = false;
            for (old, &new) in workspace.bytes_mut()[..used]
                .iter_mut()
                .zip(&source[..used])
            {
                assert!(*old != 255 && new != 255, "corrupt QSketch register");
                if new > *old {
                    *old = new;
                    changed = true;
                    stats.registers_increased += 1;
                }
            }
            if changed {
                self.collection
                    .write_at(
                        storage,
                        (page * NODE_BYTES) as u64,
                        &workspace.bytes()[..used],
                    )
                    .expect("QSketch admitted merge write");
                stats.pages_written += 1;
            }
        }
        Ok(stats)
    }
    pub fn clear(&mut self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.truncate_nodes(storage, 0)
    }

    fn increase_scale(old: u8) -> f64 {
        f64::from_bits(u64::from(1150 - u16::from(old)) << 52)
    }

    fn rank_exponential(exponential: f64, log_weight: f64) -> u8 {
        // Compute in logarithms so valid subnormal/huge weights cannot
        // underflow/overflow the intermediate exponential sample.
        // The observation has already computed -ln(uniform). Its exact value
        // is also a stronger rejection bound than 1-uniform, so a noncandidate
        // can avoid this second logarithm without changing the quantization.
        let log_exponential = exponential.log2() - log_weight;
        let rank = (-log_exponential).floor().clamp(-127.0, 127.0) as i16;
        (rank + 127) as u8
    }
}

fn estimate_histogram(histogram: &[u32; 255], m: u32) -> QSketchEstimate {
    let lower = histogram[0];
    let upper = histogram[254];
    let (estimate, status) = if lower == m {
        (0.0, QSketchStatus::BelowRegisterRange)
    } else if upper == m {
        (f64::INFINITY, QSketchStatus::AboveRegisterRange)
    } else {
        let first = (1..254).find(|&at| histogram[at] != 0).unwrap_or(254);
        let end = (first..254)
            .rev()
            .find(|&at| histogram[at] != 0)
            .map_or(first, |at| at + 1);
        let first_threshold = 2.0f64.powi(126 - first as i32);
        // Scale f(C) by C. This avoids 1/C and retains the same unique root.
        let score = |c: f64| {
            let mut value = -f64::from(lower) * c * 2.0f64.powi(126);
            let mut threshold = first_threshold;
            for &count in &histogram[first..end] {
                if count != 0 {
                    let z = c * threshold;
                    let ratio = if z == 0.0 { 1.0 } else { z / z.exp_m1() };
                    value += f64::from(count) * (ratio - z);
                }
                // Every threshold is an exact normal power of two. This
                // retains the same z bits as powi for each occupied bin.
                threshold *= 0.5;
            }
            if upper != 0 {
                let threshold = 2.0f64.powi(-127);
                let z = c * threshold;
                let ratio = if z == 0.0 { 1.0 } else { z / z.exp_m1() };
                value += f64::from(upper) * ratio;
            }
            value
        };
        // Fixed log-space bracket covers every finite interior rank. It also
        // prevents absolute-tolerance failure for tiny positive total weights.
        let (mut low, mut high) = (-200.0f64, 200.0f64);
        for _ in 0..100 {
            let mid = (low + high) * 0.5;
            if mid == low || mid == high {
                break;
            }
            if score(2.0f64.powf(mid)) > 0.0 {
                low = mid;
            } else {
                high = mid;
            }
        }
        (2.0f64.powf((low + high) * 0.5), QSketchStatus::Estimated)
    };
    QSketchEstimate {
        estimate,
        lower_registers: lower,
        upper_registers: upper,
        status,
    }
}

#[cfg(test)]
#[path = "qsketch_tests.rs"]
mod tests;
