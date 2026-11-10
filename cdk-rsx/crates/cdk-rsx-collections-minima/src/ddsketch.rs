//! Fixed-range DDSketch: logarithmic counters and relative-error quantiles.
//!
//! Independently implements the positive-domain mapping in Masson, Rim and Lee,
//! PVLDB 2019, §2.1: <https://www.vldb.org/pvldb/vol12/p2195-masson.pdf>.
//! Zero is an exact separate counter. Negative, nonfinite and out-of-range
//! observations reject; bins never collapse, so every admitted quantile keeps
//! the configured relative accuracy (subject to floating-point rounding).

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("ddsketch.rs");

use crate::{Collection, CollectionId, Error, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

pub const DDSKETCH_MAX_BATCH: usize = 4096;

/// Supported positive observation interval, inclusive. Zero is always admitted.
/// `relative_accuracy` must be in 1e-6..=0.5; bounds are in 1e-300..=1e300.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DDSketchConfig {
    pub relative_accuracy: f64,
    pub minimum: f64,
    pub maximum: f64,
}

/// Complete retained control; no ordinary heap allocation is persisted.
/// `BINS` is the maximum number of consecutive logarithmic counters, not the
/// number of observations. Counter bytes are allocated lazily in whole blocks.
#[repr(C)]
pub struct DDSketch<const BINS: usize = 2048> {
    collection: Collection,
    accuracy: f64,
    minimum: f64,
    maximum: f64,
    log_gamma: f64,
    first_index: i32,
    used_bins: u32,
    count: u64,
    zeros: u64,
}

// SAFETY: an owning retained Collection and inline numeric control only.
unsafe impl<const BINS: usize> NyxusData for DDSketch<BINS> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<const BINS: usize> DDSketch<BINS> {
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaDDSketch/fixed-positive-logarithmic/zero/rational-rank/v1",
        &[],
        &[
            crate::MINIMA_POLICY,
            SOURCE_POLICY,
            crate::width_contract("ddsketch-maximum-bins", BINS, &[]),
        ],
    );

    pub fn new(storage: &mut dyn Storage, config: DDSketchConfig) -> Result<Self> {
        const {
            assert!(
                BINS > 0 && BINS <= 65_536,
                "DDSketch bins must be in 1..=65536"
            );
        }
        let DDSketchConfig {
            relative_accuracy: accuracy,
            minimum,
            maximum,
        } = config;
        if !(1e-6..=0.5).contains(&accuracy)
            || !(1e-300..=1e300).contains(&minimum)
            || !(minimum..=1e300).contains(&maximum)
        {
            return Err(Error::InvalidInput("invalid DDSketch accuracy or range"));
        }
        let log_gamma = (2.0 * accuracy / (1.0 - accuracy)).ln_1p();
        let first_index = bin_index(minimum, log_gamma);
        let last_index = bin_index(maximum, log_gamma);
        let used_bins = (i64::from(last_index) - i64::from(first_index) + 1) as usize;
        if used_bins > BINS {
            return Err(Error::Capacity);
        }
        Ok(Self {
            collection: Collection::new(storage)?,
            accuracy,
            minimum,
            maximum,
            log_gamma,
            first_index,
            used_bins: used_bins as u32,
            count: 0,
            zeros: 0,
        })
    }

    pub const fn len(&self) -> u64 {
        self.count
    }
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub fn allocated_blocks(&self) -> usize {
        self.collection.block_count()
    }
    pub const fn bins(&self) -> u32 {
        self.used_bins
    }
    pub const fn config(&self) -> DDSketchConfig {
        DDSketchConfig {
            relative_accuracy: self.accuracy,
            minimum: self.minimum,
            maximum: self.maximum,
        }
    }

    pub fn observe(
        &mut self,
        storage: &mut dyn Storage,
        value: f64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        self.add(storage, value, 1, workspace)
    }

    /// Positive integer weights; total-count overflow rejects before writes.
    pub fn add(
        &mut self,
        storage: &mut dyn Storage,
        value: f64,
        weight: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        let slot = self.slot(value)?;
        if weight == 0 {
            return Err(Error::InvalidInput("DDSketch weight must be positive"));
        }
        let count = self.count.checked_add(weight).ok_or(Error::Capacity)?;
        self.collection.validate(storage)?;
        if let Some(slot) = slot {
            let old = if self.collection.block_count() == 0 {
                0
            } else {
                self.collection.read_at(
                    storage,
                    u64::from(slot) * 8,
                    &mut workspace.bytes_mut()[..8],
                )?;
                decode(&workspace.bytes()[..8])
            };
            self.allocate(storage);
            self.collection
                .write_at(storage, u64::from(slot) * 8, &(old + weight).to_le_bytes())
                .expect("DDSketch admitted counter write");
        } else {
            self.zeros += weight;
        }
        self.count = count;
        Ok(())
    }

    /// Preflight all values and weights, group by node and fetch each selected
    /// node span once. Transient proposed counters are bounded by batch size;
    /// they are next values, not an undo journal. No borrow crosses this call.
    pub fn observe_many(
        &mut self,
        storage: &mut dyn Storage,
        observations: &[(f64, u64)],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if observations.len() > DDSKETCH_MAX_BATCH {
            return Err(Error::Capacity);
        }
        let mut changes = Vec::<(u32, u64)>::new();
        changes
            .try_reserve_exact(observations.len())
            .map_err(|_| Error::Capacity)?;
        let mut count = self.count;
        let mut zeros = self.zeros;
        for &(value, weight) in observations {
            let slot = self.slot(value)?;
            if weight == 0 {
                return Err(Error::InvalidInput("DDSketch weight must be positive"));
            }
            count = count.checked_add(weight).ok_or(Error::Capacity)?;
            if let Some(slot) = slot {
                changes.push((slot, weight));
            } else {
                zeros += weight;
            }
        }
        self.collection.validate(storage)?;
        changes.sort_unstable_by_key(|entry| entry.0);
        let mut output = 0;
        for input in 0..changes.len() {
            let (slot, weight) = changes[input];
            if output != 0 && changes[output - 1].0 == slot {
                changes[output - 1].1 += weight;
            } else {
                changes[output] = (slot, weight);
                output += 1;
            }
        }
        changes.truncate(output);
        if self.collection.block_count() != 0 {
            let mut first = 0;
            while first < changes.len() {
                let page = changes[first].0 as usize / (NODE_BYTES / 8);
                let end = first
                    + changes[first..]
                        .partition_point(|entry| entry.0 as usize / (NODE_BYTES / 8) == page);
                let low = changes[first].0;
                let span = (changes[end - 1].0 - low + 1) as usize * 8;
                self.collection.read_at(
                    storage,
                    u64::from(low) * 8,
                    &mut workspace.bytes_mut()[..span],
                )?;
                for (slot, value) in &mut changes[first..end] {
                    let at = (*slot - low) as usize * 8;
                    *value += decode(&workspace.bytes()[at..at + 8]);
                }
                first = end;
            }
        }
        if !changes.is_empty() {
            self.allocate(storage);
        }
        let mut first = 0;
        while first < changes.len() {
            let mut end = first + 1;
            while end < changes.len()
                && end - first < NODE_BYTES / 8
                && changes[end].0 == changes[end - 1].0 + 1
            {
                end += 1;
            }
            let values = &changes[first..end];
            for ((_, value), bytes) in values.iter().zip(workspace.bytes_mut().chunks_exact_mut(8))
            {
                bytes.copy_from_slice(&value.to_le_bytes());
            }
            self.collection
                .write_at(
                    storage,
                    u64::from(values[0].0) * 8,
                    &workspace.bytes()[..values.len() * 8],
                )
                .expect("DDSketch admitted batch write");
            first = end;
        }
        self.zeros = zeros;
        self.count = count;
        Ok(())
    }

    /// Lower quantile at an exact rational probability, e.g. `(99, 100)`.
    /// Integer arithmetic chooses floor((n-1)*numerator/denominator), even above
    /// 2^53 observations. Empty returns None. Invalid probabilities reject.
    pub fn quantile(
        &self,
        storage: &dyn Storage,
        numerator: u64,
        denominator: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<Option<f64>> {
        if denominator == 0 || numerator > denominator {
            return Err(Error::InvalidInput("invalid DDSketch quantile"));
        }
        self.collection.validate(storage)?;
        if self.count == 0 {
            return Ok(None);
        }
        let rank =
            (u128::from(self.count - 1) * u128::from(numerator) / u128::from(denominator)) as u64;
        self.value_at_rank(storage, rank, workspace).map(Some)
    }

    /// Answer at most 4096 nondecreasing exact rational probabilities with one
    /// counter scan. Output order matches the probabilities, including repeats.
    /// The caller reuses both the output slice and the normal node workspace;
    /// no counter image or per-query allocation is constructed. Invalid input
    /// rejects before changing output. Empty sketches fill output with None.
    pub fn quantiles_many(
        &self,
        storage: &dyn Storage,
        probabilities: &[(u64, u64)],
        output: &mut [Option<f64>],
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if probabilities.len() > DDSKETCH_MAX_BATCH || output.len() != probabilities.len() {
            return Err(Error::Capacity);
        }
        for &(numerator, denominator) in probabilities {
            if denominator == 0 || numerator > denominator {
                return Err(Error::InvalidInput("invalid DDSketch quantile"));
            }
        }
        if probabilities.windows(2).any(|pair| {
            u128::from(pair[0].0) * u128::from(pair[1].1)
                > u128::from(pair[1].0) * u128::from(pair[0].1)
        }) {
            return Err(Error::InvalidInput("DDSketch quantiles must be sorted"));
        }
        self.collection.validate(storage)?;
        if self.count == 0 {
            output.fill(None);
            return Ok(());
        }
        if probabilities.is_empty() {
            return Ok(());
        }
        let rank_at = |index: usize| {
            let (numerator, denominator) = probabilities[index];
            (u128::from(self.count - 1) * u128::from(numerator) / u128::from(denominator)) as u64
        };
        let mut next = 0;
        let mut rank = rank_at(next);
        while rank < self.zeros {
            output[next] = Some(0.0);
            next += 1;
            if next == output.len() {
                return Ok(());
            }
            rank = rank_at(next);
        }
        let mut cumulative = self.zeros;
        for first in (0..self.used_bins as usize).step_by(NODE_BYTES / 8) {
            let bins = (self.used_bins as usize - first).min(NODE_BYTES / 8);
            self.collection.read_at(
                storage,
                first as u64 * 8,
                &mut workspace.bytes_mut()[..bins * 8],
            )?;
            for index in 0..bins {
                cumulative += decode(&workspace.bytes()[index * 8..index * 8 + 8]);
                if cumulative > rank {
                    let exponent = f64::from(self.first_index) + (first + index) as f64;
                    let value = (exponent * self.log_gamma).exp() * (1.0 - self.accuracy);
                    while cumulative > rank {
                        output[next] = Some(value);
                        next += 1;
                        if next == output.len() {
                            return Ok(());
                        }
                        rank = rank_at(next);
                    }
                }
            }
        }
        panic!("DDSketch count/counter invariant");
    }

    pub fn merge(
        &mut self,
        storage: &mut dyn Storage,
        other: &Self,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if self.config() != other.config() {
            return Err(Error::InvalidInput("incompatible DDSketch configuration"));
        }
        let count = self.count.checked_add(other.count).ok_or(Error::Capacity)?;
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        if other.count == 0 {
            return Ok(());
        }
        if other.collection.block_count() != 0 {
            let mut proposed = vec![0u64; self.used_bins as usize];
            other.read_counters(storage, &mut proposed, false, workspace)?;
            if self.collection.block_count() != 0 {
                self.read_counters(storage, &mut proposed, true, workspace)?;
            }
            self.allocate(storage);
            self.write_counters(storage, &proposed);
        }
        self.zeros += other.zeros;
        self.count = count;
        Ok(())
    }

    /// Release all whole payload blocks and reset counts; keep configuration.
    pub fn clear(&mut self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.truncate_nodes(storage, 0)?;
        self.zeros = 0;
        self.count = 0;
        Ok(())
    }

    fn slot(&self, value: f64) -> Result<Option<u32>> {
        if value == 0.0 {
            return Ok(None);
        }
        if !(self.minimum..=self.maximum).contains(&value) {
            return Err(Error::InvalidInput("DDSketch observation outside range"));
        }
        let slot = bin_index(value, self.log_gamma) - self.first_index;
        Ok(Some(slot as u32))
    }

    fn allocate(&mut self, storage: &mut dyn Storage) {
        if self.collection.block_count() == 0 {
            self.collection
                .ensure_nodes(
                    storage,
                    (self.used_bins as u64 * 8).div_ceil(NODE_BYTES as u64),
                )
                .expect("DDSketch admitted allocation");
        }
    }

    fn value_at_rank(
        &self,
        storage: &dyn Storage,
        rank: u64,
        workspace: &mut Workspace<'_>,
    ) -> Result<f64> {
        if rank < self.zeros {
            return Ok(0.0);
        }
        let mut cumulative = self.zeros;
        for first in (0..self.used_bins as usize).step_by(NODE_BYTES / 8) {
            let bins = (self.used_bins as usize - first).min(NODE_BYTES / 8);
            self.collection.read_at(
                storage,
                first as u64 * 8,
                &mut workspace.bytes_mut()[..bins * 8],
            )?;
            for index in 0..bins {
                cumulative += decode(&workspace.bytes()[index * 8..index * 8 + 8]);
                if cumulative > rank {
                    let exponent = f64::from(self.first_index) + (first + index) as f64;
                    return Ok((exponent * self.log_gamma).exp() * (1.0 - self.accuracy));
                }
            }
        }
        panic!("DDSketch count/counter invariant");
    }

    fn read_counters(
        &self,
        storage: &dyn Storage,
        output: &mut [u64],
        add: bool,
        workspace: &mut Workspace<'_>,
    ) -> Result<()> {
        if !add {
            for (page, bytes) in counter_bytes_mut(output).chunks_mut(NODE_BYTES).enumerate() {
                self.collection
                    .read_at(storage, (page * NODE_BYTES) as u64, bytes)?;
            }
            return Ok(());
        }
        for (page, counters) in output.chunks_mut(NODE_BYTES / 8).enumerate() {
            self.collection.read_at(
                storage,
                (page * NODE_BYTES) as u64,
                &mut workspace.bytes_mut()[..counters.len() * 8],
            )?;
            for (counter, bytes) in counters.iter_mut().zip(workspace.bytes().chunks_exact(8)) {
                let value = decode(bytes);
                *counter += value;
            }
        }
        Ok(())
    }

    fn write_counters(&self, storage: &mut dyn Storage, counters: &[u64]) {
        self.collection
            .write_at(storage, 0, counter_bytes(counters))
            .expect("DDSketch admitted merge write");
    }
}

fn counter_bytes(values: &[u64]) -> &[u8] {
    const {
        assert!(
            cfg!(target_endian = "little"),
            "DDSketch requires a little-endian target"
        )
    };
    // SAFETY: initialized u64s have no padding. On supported LE targets their
    // object bytes are exactly the frozen counter encoding; the view is an
    // immutable synchronous loan bounded by the input slice.
    unsafe { core::slice::from_raw_parts(values.as_ptr().cast(), core::mem::size_of_val(values)) }
}

fn counter_bytes_mut(values: &mut [u64]) -> &mut [u8] {
    const {
        assert!(
            cfg!(target_endian = "little"),
            "DDSketch requires a little-endian target"
        )
    };
    // SAFETY: every u64 bit pattern is valid and the initialized, exclusive
    // slice has no padding. No typed access overlaps this bounded byte loan.
    unsafe {
        core::slice::from_raw_parts_mut(values.as_mut_ptr().cast(), core::mem::size_of_val(values))
    }
}

fn decode(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes.try_into().unwrap())
}

fn bin_index(value: f64, log_gamma: f64) -> i32 {
    let mut index = (value.ln() / log_gamma).ceil() as i32;
    // Correct log/exp rounding at exact bin boundaries. Supported finite range
    // and accuracy keep exponent/index arithmetic far from overflow.
    while value > (f64::from(index) * log_gamma).exp() {
        index += 1;
    }
    while value <= (f64::from(index - 1) * log_gamma).exp() {
        index -= 1;
    }
    index
}

#[cfg(test)]
#[path = "ddsketch_tests.rs"]
mod tests;
