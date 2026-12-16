//! Laws that hold for Minima sketches regardless of their statistics.
//!
//! Header [kind%11, size, seed], then fixed triples (op,x,y). Kind 1 selects HLL,
//! ExaLogLog, SetSketch or QSketch through size. Cardinality sketches:
//! merge and batches agree with scalar observations in both merge directions; repeats and
//! re-merges change nothing; clear empties; a foreign seed is refused. Count-Min never
//! underestimates and merges additively. DDSketch answers within its relative accuracy.
//! OmniSketch never undercounts while unsampled. Memento, Aeris, Breadcrumb and ZOR
//! have no false negatives; a successful Aeris refinement turns its range negative.
//! PHOBIC is injective over build keys. Rateless IBLT recovers the exact difference.
//! External graph sketches return only real crossing edges, and nothing without one.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections_minima::{
    AerisConfig, AerisFilter, AerisInsert, AerisRefinement, Arena, BreadcrumbConfig,
    BreadcrumbFilter, BreadcrumbInsert, CountMinSketch, CutSample, CutScratch, DDSketch,
    DDSketchConfig, DecodeConfig, DecodeStatus, EdgeChange, EdgeUpdate, Error, ExaLogLog,
    ExternalGraphSketch, FrozenPhobic, FrozenZor, MementoConfig, MementoFilter, MementoInsert,
    MinimaHll, NodeBuffer, OmniPredicate, OmniSketch, PhobicBuildConfig, PhobicBuildError, QSketch,
    RatelessDecoder, RatelessEncoder, RatelessSymbol, SetSketch, Workspace, ZorBuildConfig,
    ZorBuildError,
    count_min::{COUNT_MIN_COUNTERS, CountMinBatchEntry, CountMinQueryEntry},
    exaloglog::ExaLogLogBatchEntry,
    hll::HllBatchEntry,
    qsketch::QSketchBatchEntry,
    set_sketch::SetSketchBatchEntry,
};
use cdk_rsx_platform::memory::VecMemory;
use std::collections::{BTreeMap, BTreeSet};

type A = Arena<VecMemory>;
type Op = (u8, u8, u8);
fn key(x: u8, y: u8) -> u64 {
    ((x as u64) << 8 | y as u64).wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// The operations shared by register-union cardinality sketches.
trait Card: Sized {
    type Estimate: PartialEq + std::fmt::Debug;
    fn make(arena: &mut A, seed: u64) -> Self;
    fn observe(&mut self, arena: &mut A, key: u64, w: &mut Workspace<'_>) -> bool;
    fn many(&mut self, arena: &mut A, keys: &[u64], w: &mut Workspace<'_>);
    fn merge(&mut self, arena: &mut A, other: &Self, w: &mut Workspace<'_>, o: &mut Workspace<'_>) -> Result<u32, Error>;
    fn estimate(&self, arena: &A, w: &mut Workspace<'_>) -> Self::Estimate;
    fn clear(&mut self, arena: &mut A);
    fn value(estimate: &Self::Estimate) -> f64;
    /// `(low, high, slack)`: an estimate for `n` keys must lie within
    /// `n * low - slack ..= n * high + slack`. A gross-estimator check, not statistics:
    /// correct sketches land far from `n`, so each band sits well beyond its measured spread.
    const BAND: (f64, f64, f64);
}
impl Card for MinimaHll<u64, 8> {
    type Estimate = cdk_rsx_collections_minima::HllEstimate;
    // 256 registers. The slack admits register collisions among a few keys.
    const BAND: (f64, f64, f64) = (0.6, 1.6, 4.0);
    fn make(arena: &mut A, seed: u64) -> Self {
        Self::new(arena, seed).unwrap()
    }
    fn observe(&mut self, arena: &mut A, key: u64, w: &mut Workspace<'_>) -> bool {
        // The narrow-scratch form must behave exactly like the workspace form.
        if key & 1 == 0 {
            MinimaHll::observe(self, arena, &key, w).unwrap()
        } else {
            self.observe_with_scratch(arena, &key, &mut [0xa5; 8]).unwrap()
        }
    }
    fn many(&mut self, arena: &mut A, keys: &[u64], w: &mut Workspace<'_>) {
        let (first, second) = keys.split_at(keys.len() / 2);
        self.observe_many(arena, first, w).unwrap();
        let mut scratch = vec![HllBatchEntry::default(); second.len()];
        self.observe_many_with_scratch(arena, second, &mut scratch, w).unwrap();
    }
    fn merge(&mut self, arena: &mut A, other: &Self, w: &mut Workspace<'_>, o: &mut Workspace<'_>) -> Result<u32, Error> {
        MinimaHll::merge(self, arena, other, w, o).map(|stats| stats.registers_increased)
    }
    fn estimate(&self, arena: &A, w: &mut Workspace<'_>) -> Self::Estimate {
        MinimaHll::estimate(self, arena, w).unwrap()
    }
    fn clear(&mut self, arena: &mut A) {
        MinimaHll::clear(self, arena).unwrap();
    }
    fn value(estimate: &Self::Estimate) -> f64 {
        estimate.estimate
    }
}
impl Card for ExaLogLog<u64, 8> {
    type Estimate = cdk_rsx_collections_minima::ExaLogLogEstimate;
    // 256 registers with history bits: about a quarter of the HLL spread.
    const BAND: (f64, f64, f64) = (0.8, 1.2, 4.0);
    fn make(arena: &mut A, seed: u64) -> Self {
        Self::new(arena, seed).unwrap()
    }
    fn observe(&mut self, arena: &mut A, key: u64, w: &mut Workspace<'_>) -> bool {
        ExaLogLog::observe(self, arena, &key, w).unwrap()
    }
    fn many(&mut self, arena: &mut A, keys: &[u64], w: &mut Workspace<'_>) {
        let mut scratch = vec![ExaLogLogBatchEntry::default(); keys.len()];
        self.observe_many(arena, keys, &mut scratch, w).unwrap();
    }
    fn merge(&mut self, arena: &mut A, other: &Self, w: &mut Workspace<'_>, o: &mut Workspace<'_>) -> Result<u32, Error> {
        ExaLogLog::merge(self, arena, other, o, w).map(|stats| stats.registers_changed)
    }
    fn estimate(&self, arena: &A, w: &mut Workspace<'_>) -> Self::Estimate {
        ExaLogLog::estimate(self, arena, w).unwrap()
    }
    fn clear(&mut self, arena: &mut A) {
        ExaLogLog::clear(self, arena).unwrap();
    }
    fn value(estimate: &Self::Estimate) -> f64 {
        estimate.estimate
    }
}
impl Card for SetSketch<u64, 64> {
    type Estimate = cdk_rsx_collections_minima::SetSketchEstimate;
    // 64 registers: relative error does not depend on n, and is measured slightly
    // narrower than QSketch's, so it shares that band.
    const BAND: (f64, f64, f64) = (0.4, 2.6, 0.0);
    fn make(arena: &mut A, seed: u64) -> Self {
        Self::new(arena, seed).unwrap()
    }
    fn observe(&mut self, arena: &mut A, key: u64, w: &mut Workspace<'_>) -> bool {
        SetSketch::observe(self, arena, &key, w).unwrap().registers_increased != 0
    }
    fn many(&mut self, arena: &mut A, keys: &[u64], w: &mut Workspace<'_>) {
        let mut scratch: Vec<SetSketchBatchEntry> = keys.iter().map(|_| Default::default()).collect();
        self.observe_many(arena, keys, &mut scratch, w).unwrap();
    }
    fn merge(&mut self, arena: &mut A, other: &Self, w: &mut Workspace<'_>, o: &mut Workspace<'_>) -> Result<u32, Error> {
        SetSketch::merge(self, arena, other, o, w).map(|stats| stats.registers_increased)
    }
    fn estimate(&self, arena: &A, w: &mut Workspace<'_>) -> Self::Estimate {
        SetSketch::estimate(self, arena, w).unwrap()
    }
    fn clear(&mut self, arena: &mut A) {
        SetSketch::clear(self, arena).unwrap();
    }
    fn value(estimate: &Self::Estimate) -> f64 {
        estimate.estimate
    }
}
impl Card for QSketch<u64, 64> {
    type Estimate = cdk_rsx_collections_minima::QSketchEstimate;
    // 64 registers: relative error does not depend on n. With uniform hashes, a
    // Chernoff bound over independent registers puts leaving this at 9e-10 per input.
    const BAND: (f64, f64, f64) = (0.4, 2.6, 0.0);
    fn make(arena: &mut A, seed: u64) -> Self {
        Self::new(arena, seed).unwrap()
    }
    fn observe(&mut self, arena: &mut A, key: u64, w: &mut Workspace<'_>) -> bool {
        QSketch::observe(self, arena, &key, w).unwrap().registers_increased != 0
    }
    fn many(&mut self, arena: &mut A, keys: &[u64], w: &mut Workspace<'_>) {
        let mut scratch: Vec<QSketchBatchEntry> = keys.iter().map(|_| Default::default()).collect();
        self.observe_many(arena, keys, &mut scratch, w).unwrap();
    }
    fn merge(&mut self, arena: &mut A, other: &Self, w: &mut Workspace<'_>, o: &mut Workspace<'_>) -> Result<u32, Error> {
        QSketch::merge(self, arena, other, o, w).map(|stats| stats.registers_increased)
    }
    fn estimate(&self, arena: &A, w: &mut Workspace<'_>) -> Self::Estimate {
        QSketch::estimate(self, arena, w).unwrap()
    }
    fn clear(&mut self, arena: &mut A) {
        QSketch::clear(self, arena).unwrap();
    }
    fn value(estimate: &Self::Estimate) -> f64 {
        estimate.estimate
    }
}
// Equal estimates alone can hide a permutation of registers. Register union
// must report zero changes in both directions for equivalent sketches.
fn same_registers<S: Card>(arena: &mut A, a: &mut S, b: &mut S, w: &mut Workspace<'_>, o: &mut Workspace<'_>) {
    assert_eq!(a.merge(arena, b, w, o).unwrap(), 0, "missing registers in first sketch");
    assert_eq!(b.merge(arena, a, w, o).unwrap(), 0, "missing registers in second sketch");
}
fn union_law<S: Card>(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>, o: &mut Workspace<'_>) {
    let (mut left, mut right) = (S::make(arena, seed), S::make(arena, seed));
    let (mut scalar, mut batch) = (S::make(arena, seed), S::make(arena, seed));
    let mut keys = Vec::new();
    let mut distinct = BTreeSet::new();
    for (op, x, y) in ops {
        for i in 0..1 + (*op >> 4) {
            let k = key(*x, y.wrapping_add(i));
            let target = if op & 1 == 0 { &mut left } else { &mut right };
            target.observe(arena, k, w);
            scalar.observe(arena, k, w);
            assert!(!scalar.observe(arena, k, w), "a repeated key changed the sketch");
            keys.push(k);
            distinct.insert(k);
        }
    }
    for chunk in keys.chunks(256) {
        batch.many(arena, chunk, w);
    }
    let want = scalar.estimate(arena, w);
    assert_eq!(batch.estimate(arena, w), want, "batch differs from scalar");
    same_registers(arena, &mut scalar, &mut batch, w, o);
    left.merge(arena, &right, w, o).unwrap();
    assert_eq!(left.estimate(arena, w), want, "merge differs from the union");
    same_registers(arena, &mut scalar, &mut left, w, o);
    assert_eq!(left.merge(arena, &right, w, o).unwrap(), 0, "repeated merge changed registers");
    assert_eq!(left.estimate(arena, w), want, "merge is not idempotent");
    let mut empty = S::make(arena, seed);
    assert_eq!(left.merge(arena, &empty, w, o).unwrap(), 0, "empty merge changed registers");
    assert_eq!(left.estimate(arena, w), want, "merging empty changed the sketch");
    let mut foreign = S::make(arena, seed.wrapping_add(1));
    foreign.observe(arena, u64::MAX, w);
    assert!(left.merge(arena, &foreign, w, o).is_err(), "foreign seed admitted");
    same_registers(arena, &mut scalar, &mut left, w, o);
    assert_eq!(left.estimate(arena, w), want, "refused merge changed the sketch");
    let (n, value) = (distinct.len() as f64, S::value(&want));
    let (low, high, slack) = S::BAND;
    assert!(n * low - slack <= value && value <= n * high + slack, "estimate {value} for {n} keys");
    let blank = empty.estimate(arena, w);
    scalar.clear(arena);
    assert_eq!(scalar.estimate(arena, w), blank, "clear left state behind");
    same_registers(arena, &mut scalar, &mut empty, w, o);
    if let Some(k) = keys.first() {
        scalar.observe(arena, *k, w);
        let mut fresh = S::make(arena, seed);
        fresh.observe(arena, *k, w);
        assert_eq!(scalar.estimate(arena, w), fresh.estimate(arena, w), "reuse after clear");
        same_registers(arena, &mut scalar, &mut fresh, w, o);
    }
}
fn count_min(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>) {
    let mut left = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let mut right = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let mut scalar = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let mut batch = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let mut model = BTreeMap::<u64, u64>::new();
    let mut updates = Vec::new();
    for (op, x, y) in ops {
        let (k, weight) = (key(*x, *y % 32), 1 + *y as u64);
        let target = if op & 1 == 0 { &mut left } else { &mut right };
        target.add(arena, &k, weight, w).unwrap();
        scalar.add(arena, &k, weight, w).unwrap();
        updates.push((k, weight));
        *model.entry(k).or_default() += weight;
        assert!(scalar.estimate(arena, &k, w).unwrap() >= model[&k], "Count-Min underestimated");
    }
    assert_eq!(scalar.add(arena, &1, 0, w).is_err(), true, "zero weight admitted");
    batch.add_many(arena, &updates, w).unwrap();
    left.merge(arena, &right, w).unwrap();
    // Every staged path must reach the same counters as scalar additions.
    let mut staged = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let mut dense = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let mut merged = CountMinSketch::<u64>::new(arena, seed).unwrap();
    let len = CountMinSketch::<u64>::batch_scratch_len(updates.len()).unwrap();
    let mut entries: Vec<CountMinBatchEntry> = (0..len).map(|_| Default::default()).collect();
    staged.add_many_with_scratch(arena, &updates, &mut entries, w).unwrap();
    let mut counters = vec![0u64; COUNT_MIN_COUNTERS];
    dense.add_many_dense_with_scratch(arena, &updates, &mut counters, w).unwrap();
    merged.merge_with_scratch(arena, &scalar, &mut counters, w).unwrap();
    let mut probes: Vec<u64> = model.keys().copied().collect();
    probes.extend((0..16).map(|i| key(i, 200)));
    let mut out = vec![0; probes.len()];
    scalar.estimate_many(arena, &probes, &mut out, w).unwrap();
    let len = CountMinSketch::<u64>::estimate_scratch_len(probes.len()).unwrap();
    let mut queries: Vec<CountMinQueryEntry> = (0..len).map(|_| Default::default()).collect();
    let mut grouped = vec![0; probes.len()];
    scalar.estimate_many_with_scratch(arena, &probes, &mut grouped, &mut queries, w).unwrap();
    assert_eq!(grouped, out, "grouped estimate");
    for (k, many) in probes.iter().zip(&out) {
        let one = scalar.estimate(arena, k, w).unwrap();
        assert_eq!(*many, one, "batch estimate");
        assert_eq!(staged.estimate(arena, k, w).unwrap(), one, "staged add differs");
        assert_eq!(dense.estimate(arena, k, w).unwrap(), one, "dense add differs");
        assert_eq!(merged.estimate(arena, k, w).unwrap(), one, "staged merge differs");
        assert_eq!(left.estimate(arena, k, w).unwrap(), one, "merge is not additive");
        assert_eq!(batch.estimate(arena, k, w).unwrap(), one, "batch add differs");
        assert!(one >= model.get(k).copied().unwrap_or(0), "Count-Min underestimated");
    }
    let foreign = CountMinSketch::<u64>::new(arena, seed.wrapping_add(1)).unwrap();
    assert!(left.merge(arena, &foreign, w).is_err(), "foreign seed admitted");
    let mut full = CountMinSketch::<u64>::new(arena, seed).unwrap();
    full.add(arena, &7, u64::MAX, w).unwrap();
    assert_eq!(full.add(arena, &7, 1, w), Err(Error::Overflow));
    assert_eq!(full.estimate(arena, &7, w).unwrap(), u64::MAX, "refused add changed a counter");
    for sketch in [left, right, scalar, batch, foreign, full, staged, dense, merged] {
        sketch.retire(arena).unwrap();
    }
}
/// Register comparisons are exact, whatever the likelihood estimate concludes.
fn joint_law(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>, o: &mut Workspace<'_>) {
    type S = SetSketch<u64, 64>;
    let (mut left, mut right, mut same) = (S::new(arena, seed).unwrap(), S::new(arena, seed).unwrap(), S::new(arena, seed).unwrap());
    for (op, x, y) in ops {
        let k = key(*x, *y);
        if op & 1 == 0 {
            SetSketch::observe(&mut left, arena, &k, w).unwrap();
            SetSketch::observe(&mut same, arena, &k, w).unwrap();
        } else {
            SetSketch::observe(&mut right, arena, &k, w).unwrap();
        }
    }
    let there = left.joint(arena, &right, o, w).unwrap();
    let back = right.joint(arena, &left, o, w).unwrap();
    assert_eq!(there.left_greater_registers + there.right_greater_registers + there.equal_registers, 64);
    assert_eq!(there.left_greater_registers, back.right_greater_registers, "joint is not symmetric");
    assert_eq!(there.equal_registers, back.equal_registers, "joint is not symmetric");
    assert!((0.0..=1.0).contains(&there.jaccard), "jaccard {}", there.jaccard);
    let identical = left.joint(arena, &same, o, w).unwrap();
    assert_eq!(identical.equal_registers, 64, "equal sketches differ");
    let peers = [&right, &same];
    let mut many = [there; 2];
    left.joint_many(arena, &peers, &mut many, o, w).unwrap();
    assert_eq!(many[0], there, "joint_many differs from joint");
    assert_eq!(many[1], identical, "joint_many differs from joint");
    let mut reference = vec![0xa5; 2 * 64];
    let mut scratched = [back; 2];
    left.joint_many_with_scratch(arena, &peers, &mut scratched, &mut reference, w).unwrap();
    assert_eq!(scratched, many, "scratched joint differs");
    let foreign = S::new(arena, seed.wrapping_add(1)).unwrap();
    assert!(left.joint(arena, &foreign, o, w).is_err(), "foreign seed admitted");
}
const ACCURACY: f64 = 0.01;
fn dd_value(x: u8, y: u8) -> f64 {
    if x == 0 {
        0.0
    } else {
        0.001 * 1.15f64.powi(x as i32 % 190) * (1.0 + y as f64 / 1000.0)
    }
}
fn ddsketch(arena: &mut A, ops: &[Op], w: &mut Workspace<'_>) {
    let config = DDSketchConfig { relative_accuracy: ACCURACY, minimum: 0.001, maximum: 1e9 };
    let mut left = DDSketch::<2048>::new(arena, config).unwrap();
    let mut right = DDSketch::<2048>::new(arena, config).unwrap();
    let mut scalar = DDSketch::<2048>::new(arena, config).unwrap();
    let mut batch = DDSketch::<2048>::new(arena, config).unwrap();
    let mut rows: Vec<(f64, u64)> = Vec::new();
    for (op, x, y) in ops {
        let (value, weight) = (dd_value(*x, *y), 1 + (*op as u64 >> 4));
        let target = if op & 1 == 0 { &mut left } else { &mut right };
        target.add(arena, value, weight, w).unwrap();
        scalar.add(arena, value, weight, w).unwrap();
        rows.push((value, weight));
    }
    for bad in [-1.0, f64::NAN, f64::INFINITY, 0.0005, 2e9] {
        let before = scalar.len();
        assert!(scalar.observe(arena, bad, w).is_err(), "{bad} admitted");
        assert_eq!(scalar.len(), before);
    }
    batch.observe_many(arena, &rows, w).unwrap();
    left.merge(arena, &right, w).unwrap();
    let total: u64 = rows.iter().map(|r| r.1).sum();
    assert_eq!(scalar.len(), total);
    assert_eq!(left.len(), total);
    rows.sort_by(|p, q| p.0.total_cmp(&q.0));
    let probabilities = [(0, 1), (1, 100), (1, 4), (1, 2), (3, 4), (99, 100), (1, 1)];
    let mut many = [None; 7];
    scalar.quantiles_many(arena, &probabilities, &mut many, w).unwrap();
    for ((num, den), answer) in probabilities.iter().zip(many) {
        let got = scalar.quantile(arena, *num, *den, w).unwrap();
        assert_eq!(got, answer, "batch quantile");
        assert_eq!(left.quantile(arena, *num, *den, w).unwrap(), got, "merge differs");
        assert_eq!(batch.quantile(arena, *num, *den, w).unwrap(), got, "batch add differs");
        match got {
            None => assert_eq!(total, 0, "empty answer for a populated sketch"),
            Some(got) => {
                let rank = (total - 1) as u128 * *num as u128 / *den as u128;
                let (mut seen, mut truth) = (0u128, 0.0);
                for (value, weight) in &rows {
                    seen += *weight as u128;
                    if seen > rank {
                        truth = *value;
                        break;
                    }
                }
                if truth == 0.0 {
                    assert_eq!(got, 0.0, "zero is exact");
                } else {
                    let error = (got - truth).abs() / truth;
                    assert!(error <= ACCURACY * (1.0 + 1e-9), "quantile {got} for {truth}");
                }
            }
        }
    }
    assert!(scalar.quantile(arena, 1, 0, w).is_err(), "zero denominator");
    assert!(scalar.quantile(arena, 2, 1, w).is_err(), "probability above one");
    scalar.clear(arena).unwrap();
    assert!(scalar.is_empty());
    assert_eq!(scalar.quantile(arena, 1, 2, w).unwrap(), None);
}
fn omni(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>, o: &mut Workspace<'_>) {
    type O = OmniSketch<u64, u64, 3, 3, 8, 128>;
    let mut left = O::new(arena, seed).unwrap();
    let mut right = O::new(arena, seed).unwrap();
    let mut whole = O::new(arena, seed).unwrap();
    let mut rows: Vec<[u64; 3]> = Vec::new();
    let mut serial = 1u64;
    for (op, x, y) in ops {
        for i in 0..1 + (*op >> 4) {
            let attributes = [*x as u64 % 8, *y as u64 % 8, (*x ^ *y ^ i) as u64 % 8];
            let id = serial.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            serial += 1;
            let target = if op & 1 == 0 { &mut left } else { &mut right };
            target.append(arena, &id, &attributes, w).unwrap();
            whole.append(arena, &id, &attributes, w).unwrap();
            rows.push(attributes);
        }
    }
    assert_eq!(whole.count(), rows.len() as u64);
    left.merge_disjoint(arena, &right, o, w).unwrap();
    assert_eq!(left.count(), whole.count());
    for (op, x, y) in ops.iter().take(16) {
        let mut predicates = Vec::new();
        if op & 2 != 0 {
            predicates.push(OmniPredicate { attribute: 0, value: *x as u64 % 8 });
        }
        if op & 4 != 0 {
            predicates.push(OmniPredicate { attribute: 1, value: *y as u64 % 8 });
        }
        if op & 8 != 0 {
            predicates.push(OmniPredicate { attribute: 2, value: (*x ^ *y) as u64 % 8 });
        }
        let truth = rows
            .iter()
            .filter(|r| predicates.iter().all(|p| r[p.attribute] == p.value))
            .count() as f64;
        let got = whole.query(arena, &predicates, w).unwrap();
        assert_eq!(left.query(arena, &predicates, w).unwrap().estimate, got.estimate, "merge differs");
        if predicates.is_empty() {
            assert_eq!(got.estimate, rows.len() as f64, "empty predicates count the stream");
        } else if !got.sampled {
            assert!(got.estimate >= truth, "unsampled estimate {} below {truth}", got.estimate);
        }
    }
    assert!(whole.query(arena, &[OmniPredicate { attribute: 3, value: 0 }], w).is_err(), "attribute domain");
    let foreign = O::new(arena, seed.wrapping_add(1)).unwrap();
    assert!(left.merge_disjoint(arena, &foreign, o, w).is_err(), "foreign seed admitted");
}
fn range_key(x: u8, y: u8) -> u64 {
    (1 << 20) + ((x as u64) << 8 | y as u64)
}
fn memento(arena: &mut A, ops: &[Op], size: u8, seed: u64, w: &mut Workspace<'_>) {
    let config = MementoConfig {
        quotient_bits: 5 + size % 4,
        fingerprint_bits: 8,
        max_range_len: 16,
        max_keys: 256,
        max_shift_slots: 256,
        seed,
    };
    let mut filter = MementoFilter::new(arena, config).unwrap();
    let mut model = BTreeSet::new();
    for (op, x, y) in ops {
        let k = range_key(*x, *y);
        match op % 4 {
            0 => {
                if !model.contains(&k) && filter.try_insert(arena, k, w).unwrap() == MementoInsert::Inserted {
                    model.insert(k);
                }
            }
            1 => {
                if let Some(old) = model.iter().nth(*x as usize % model.len().max(1)).copied() {
                    assert!(filter.remove_known_present(arena, old, w).unwrap());
                    model.remove(&old);
                }
            }
            2 => {
                let fresh: Vec<u64> = (0..*y % 32)
                    .map(|i| range_key(x.wrapping_add(i), i))
                    .filter(|k| !model.contains(k))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let results = filter.try_insert_many(arena, &fresh, w).unwrap();
                assert_eq!(results.len(), fresh.len());
                for (k, result) in fresh.iter().zip(results) {
                    if result == MementoInsert::Inserted {
                        model.insert(*k);
                    }
                }
            }
            _ => {
                let gone: Vec<u64> = model.iter().copied().take(*y as usize % 16).collect();
                let results = filter.remove_known_present_many(arena, &gone, w).unwrap();
                assert!(results.iter().all(|removed| *removed), "known key not removed");
                for k in &gone {
                    model.remove(k);
                }
            }
        }
        assert_eq!(filter.len(), model.len() as u64);
        filter.check_integrity(arena, w).unwrap();
        for k in &model {
            assert!(filter.may_contain(arena, *k, w).unwrap(), "Memento denied a key");
            let lower = k.saturating_sub(*x as u64 % 16);
            assert!(filter.may_contain_range(arena, lower, lower + 15, w).unwrap(), "Memento denied a range");
        }
        assert!(filter.may_contain_range(arena, 10, 10 + 16, w).is_err(), "range budget");
        assert!(filter.may_contain_range(arena, 11, 10, w).is_err(), "reversed range");
    }
    filter.retire(arena).unwrap();
}
fn aeris(arena: &mut A, ops: &[Op], size: u8, seed: u64, w: &mut Workspace<'_>) {
    let config = AerisConfig {
        quotient_bits: 5 + size % 4,
        remainder_bits: 2,
        max_range_len: 16,
        max_keys: 256,
        max_shift_slots: 256,
        max_fingerprint_bits: 128,
        seed,
    };
    let mut filter = AerisFilter::new(arena, config).unwrap();
    let mut model = BTreeSet::new();
    for (op, x, y) in ops {
        let k = range_key(*x, *y);
        match op % 4 {
            0 => {
                if !model.contains(&k) && filter.try_insert(arena, k, w).unwrap() == AerisInsert::Inserted {
                    model.insert(k);
                }
            }
            1 => {
                if let Some(old) = model.iter().nth(*x as usize % model.len().max(1)).copied() {
                    let backing: Vec<u64> = model.iter().copied().collect();
                    assert!(filter.remove_known_present(arena, old, &backing, w).unwrap());
                    model.remove(&old);
                }
            }
            2 => {
                // Probe a range next to the keys; refine it only if it has no key.
                let lower = range_key(*y, *x);
                let upper = lower + *y as u64 % 16;
                let backing: Vec<u64> = model.iter().copied().collect();
                let occupied = model.range(lower..=upper).next().is_some();
                if filter.may_contain_range(arena, lower, upper, w).unwrap() {
                    match filter.refine_false_positive(arena, lower, upper, &backing, w).unwrap() {
                        AerisRefinement::NotFalsePositive => assert!(occupied, "false positive unrecognized"),
                        AerisRefinement::Refined => {
                            assert!(!occupied, "refined a true positive");
                            assert!(!filter.may_contain_range(arena, lower, upper, w).unwrap(), "refined range stayed positive");
                        }
                        AerisRefinement::Full | AerisRefinement::FingerprintLimit => {
                            assert!(filter.may_contain_range(arena, lower, upper, w).unwrap(), "refused refinement changed it");
                        }
                    }
                } else {
                    assert!(!occupied, "Aeris denied an occupied range");
                }
            }
            _ => {
                let fresh: Vec<u64> = (0..*y % 16)
                    .map(|i| range_key(x.wrapping_add(i), i))
                    .filter(|k| !model.contains(k))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let results = filter.try_insert_many(arena, &fresh, w).unwrap();
                assert_eq!(results.len(), fresh.len());
                for (k, result) in fresh.iter().zip(results) {
                    if result == AerisInsert::Inserted {
                        model.insert(*k);
                    }
                }
                let backing: Vec<u64> = model.iter().copied().collect();
                let gone: Vec<u64> = model.iter().copied().take(*x as usize % 4).collect();
                let results = filter.remove_known_present_many(arena, &gone, &backing, w).unwrap();
                assert!(results.iter().all(|removed| *removed), "known key not removed");
                for k in &gone {
                    model.remove(k);
                }
            }
        }
        assert_eq!(filter.len(), model.len() as u64);
        for k in &model {
            assert!(filter.may_contain(arena, *k, w).unwrap(), "Aeris denied a key");
        }
    }
    filter.retire(arena).unwrap();
}
fn breadcrumb(arena: &mut A, ops: &[Op], size: u8, seed: u64, w: &mut Workspace<'_>) {
    let config = BreadcrumbConfig { primary_buckets: 4 << (size % 6), seed };
    let mut filter = BreadcrumbFilter::<u64>::new(arena, config).unwrap();
    let mut model = BTreeMap::<u64, u64>::new();
    for (step, (op, x, y)) in ops.iter().enumerate() {
        if op & 1 == 0 {
            // Bursts fill a 48-entry primary bucket, forcing overflow within an input.
            for i in 0..1 + (*op >> 2) {
                let k = key(*x, y.wrapping_add(i));
                if filter.try_insert(arena, &k, w).unwrap() == BreadcrumbInsert::Inserted {
                    *model.entry(k).or_default() += 1;
                    assert!(filter.may_contain(arena, &k, w).unwrap(), "fresh key denied");
                    assert!(filter.count(arena, &k, w).unwrap() >= model[&k], "fresh key undercounted");
                }
            }
        } else if let Some(old) = model.keys().nth(*x as usize % model.len().max(1)).copied() {
            assert!(filter.remove_known_present(arena, &old, w).unwrap(), "known key not removed");
            let left = model.get_mut(&old).unwrap();
            *left -= 1;
            if *left == 0 {
                model.remove(&old);
            }
        }
        let total: u64 = model.values().sum();
        assert_eq!(filter.len(), total);
        assert!(filter.capacity() >= total);
        if crate::full_check(step) || step + 1 == ops.len() {
            for (k, count) in &model {
                assert!(filter.may_contain(arena, k, w).unwrap(), "Breadcrumb denied a key");
                assert!(filter.count(arena, k, w).unwrap() >= *count, "Breadcrumb undercounted");
            }
            let (mut cursor, mut seen) = (Some(0), 0);
            while let Some(first) = cursor {
                cursor = filter.scan_fingerprints(arena, first, 1 + *y as u32 % 5, |_| seen += 1, w).unwrap();
            }
            assert_eq!(seen, total, "scan lost occurrences");
        }
    }
    filter.retire(arena).unwrap();
}
fn built_keys(ops: &[Op]) -> Vec<u64> {
    ops.iter()
        .flat_map(|(_, x, y)| (0..*x % 32).map(move |i| key(*y, i)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
fn zor(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>) {
    let keys = built_keys(ops);
    let config = ZorBuildConfig { seed, ..ZorBuildConfig::default() };
    let mut filter = FrozenZor::<u64>::build(arena, keys.clone(), config, w).unwrap();
    assert_eq!(filter.len(), keys.len() as u64);
    for k in &keys {
        assert!(filter.may_contain(arena, k, w).unwrap(), "ZOR denied a key");
    }
    let half: Vec<u64> = keys.iter().copied().step_by(2).collect();
    filter.replace(arena, half.clone(), config, w).unwrap();
    assert_eq!(filter.len(), half.len() as u64);
    for k in &half {
        assert!(filter.may_contain(arena, k, w).unwrap(), "replaced ZOR denied a key");
    }
    if let Some(first) = keys.first() {
        let mut twice = keys.clone();
        twice.push(*first);
        assert!(matches!(FrozenZor::<u64>::build(arena, twice, config, w), Err(ZorBuildError::DuplicateKey)));
    }
}
fn phobic(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>) {
    let keys = built_keys(ops);
    let config = PhobicBuildConfig { seed, ..PhobicBuildConfig::default() };
    match FrozenPhobic::<u64>::build(arena, keys.clone(), config, w) {
        Ok(hash) => {
            assert_eq!(hash.len(), keys.len() as u64);
            let mut seen = BTreeSet::new();
            for k in &keys {
                let index = hash.index(arena, k, w).unwrap().expect("build key has an index");
                assert!(index < keys.len() as u64, "index outside the minimal range");
                assert!(seen.insert(index), "two build keys share an index");
            }
        }
        Err(PhobicBuildError::PilotExhausted { .. }) => {}
        Err(error) => panic!("distinct keys refused: {error:?}"),
    }
    if let Some(first) = keys.first() {
        let mut twice = keys.clone();
        twice.push(*first);
        assert!(matches!(FrozenPhobic::<u64>::build(arena, twice, config, w), Err(PhobicBuildError::DuplicateKey)));
    }
}
fn encoder(arena: &mut A, version: u64, seed: u64, ids: &[u64], w: &mut Workspace<'_>) -> RatelessEncoder {
    let mut encoder = RatelessEncoder::new(&mut *arena, version, seed, ids.len() as u32, 2048).unwrap();
    encoder.add_sorted(&mut *arena, ids, w).unwrap();
    encoder
}
fn symbol(encoder: &mut RatelessEncoder, arena: &mut A, budget: u32, w: &mut Workspace<'_>) -> RatelessSymbol {
    loop {
        let progress = encoder.next(&mut *arena, budget, w).unwrap();
        assert!(progress.work <= budget, "encoder exceeded its work budget");
        if let Some(symbol) = progress.symbol {
            return symbol;
        }
    }
}
fn rateless(arena: &mut A, ops: &[Op], seed: u64, w: &mut Workspace<'_>) {
    let (mut source, mut target) = (BTreeSet::new(), BTreeSet::new());
    for (op, x, y) in ops {
        let id = key(*x, *y);
        match op % 3 {
            0 => {
                source.insert(id);
            }
            1 => {
                target.insert(id);
            }
            _ => {
                source.insert(id);
                target.insert(id);
            }
        }
    }
    let (a, b): (Vec<u64>, Vec<u64>) = (source.iter().copied().collect(), target.iter().copied().collect());
    let budget = 1 + seed as u32 % 32;
    let mut x = encoder(arena, 40, seed, &a, w);
    let mut y = encoder(arena, 41, seed, &b, w);
    let config = DecodeConfig {
        source_version: 40,
        target_version: 41,
        seed,
        source_items: a.len() as u32,
        target_items: b.len() as u32,
        max_symbols: 2048,
        max_differences: (a.len() + b.len()) as u32,
    };
    let mut decoder = RatelessDecoder::new(&mut *arena, config).unwrap();
    for _ in 0..config.max_symbols {
        let (left, right) = (symbol(&mut x, arena, budget, w), symbol(&mut y, arena, budget, w));
        decoder.feed(&*arena, left, right, w).unwrap();
        while decoder.status() == DecodeStatus::Working {
            assert!(decoder.advance(&mut *arena, budget, w).unwrap().work <= budget, "decoder work budget");
        }
        if decoder.status() == DecodeStatus::Complete {
            break;
        }
        assert_eq!(decoder.status(), DecodeStatus::AwaitingSymbol);
    }
    assert_eq!(decoder.status(), DecodeStatus::Complete, "a small difference must decode");
    let want: BTreeSet<(u64, i64)> = source
        .difference(&target)
        .map(|id| (*id, 1))
        .chain(target.difference(&source).map(|id| (*id, -1)))
        .collect();
    assert_eq!(decoder.recovered() as usize, want.len(), "recovered count");
    let got: BTreeSet<(u64, i64)> = (0..decoder.recovered())
        .map(|i| decoder.difference(&*arena, i, w).unwrap().unwrap())
        .collect();
    assert_eq!(got, want, "recovered difference");
    assert_eq!(decoder.difference(&*arena, decoder.recovered(), w).unwrap(), None);
    if let Some(first) = a.first() {
        let mut duplicate = RatelessEncoder::new(&mut *arena, 42, seed, 2, 16).unwrap();
        assert!(duplicate.add_sorted(&mut *arena, &[*first, *first], w).is_err(), "duplicate id admitted");
    }
}
fn check_sample(sample: CutSample, cut: &BTreeSet<u32>, edges: &BTreeSet<(u32, u32)>) {
    let crossing = edges.iter().any(|(u, v)| cut.contains(u) != cut.contains(v));
    match sample {
        CutSample::NoSample => {}
        CutSample::Edge { u, v } => {
            let edge = (u.min(v), u.max(v));
            assert!(edges.contains(&edge), "sampled a nonexistent edge {edge:?}");
            assert_ne!(cut.contains(&u), cut.contains(&v), "sampled edge does not cross");
        }
    }
    if !crossing {
        assert_eq!(sample, CutSample::NoSample, "a cut with no edges returned a sample");
    }
}
fn graph_sketch(arena: &mut A, ops: &[Op], size: u8, seed: u64, w: &mut Workspace<'_>) {
    let vertices = 8 + size as u32 % 25;
    let mut sketch = ExternalGraphSketch::new(&mut *arena, vertices, seed).unwrap();
    let mut edges = BTreeSet::new();
    for (op, x, y) in ops {
        let (u, v) = (*x as u32 % vertices, *y as u32 % vertices);
        if u != v {
            let edge = (u.min(v), u.max(v));
            let change = if edges.insert(edge) {
                EdgeChange::Insert
            } else {
                edges.remove(&edge);
                EdgeChange::Delete
            };
            sketch.ingest(&mut *arena, &[EdgeUpdate { u, v, change }], w).unwrap();
        }
        if op & 3 == 0 {
            let mut scratch = CutScratch::new();
            while !sketch.flush(&mut *arena, 1 + *x as u32 % 4, w).unwrap().done {}
            assert_eq!(sketch.pending_endpoints(), 0);
            let subset: Vec<u32> = (0..vertices).filter(|i| (*x as u32 ^ *y as u32 * 31) >> (i % 8) & 1 != 0).collect();
            let cut: BTreeSet<u32> = subset.iter().copied().collect();
            let result = sketch.sample_cut(&*arena, &subset, &mut scratch, w).unwrap();
            check_sample(result.sample, &cut, &edges);
            let every: Vec<u32> = (0..vertices).collect();
            let whole = sketch.sample_cut(&*arena, &every, &mut scratch, w).unwrap();
            assert_eq!(whole.sample, CutSample::NoSample, "the full vertex set has no cut");
            let prefixes = [0, subset.len() as u32 / 2, subset.len() as u32];
            let mut output = [CutSample::NoSample; 3];
            sketch.sample_prefixes(&*arena, &subset, &prefixes, &mut output, &mut scratch, w).unwrap();
            for (length, sample) in prefixes.iter().zip(output) {
                let part: BTreeSet<u32> = subset[..*length as usize].iter().copied().collect();
                check_sample(sample, &part, &edges);
                let alone = sketch.sample_cut(&*arena, &subset[..*length as usize], &mut scratch, w).unwrap();
                assert_eq!(sample, alone.sample, "prefix differs from its direct cut");
            }
        } else if op & 3 == 1 && sketch.pending_endpoints() != 0 {
            let mut scratch = CutScratch::new();
            assert!(sketch.sample_cut(&*arena, &[0], &mut scratch, w).is_err(), "query before flush");
        }
    }
}
pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let (kind, size, seed) = (input.byte() % 11, input.byte(), input.byte() as u64);
    let mut ops: Vec<Op> = Vec::new();
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        ops.push((op, input.byte(), input.byte()));
    }
    let mut arena = Arena::format(VecMemory::new()).unwrap();
    let (mut first, mut second) = (NodeBuffer::new(), NodeBuffer::new());
    let (w, o) = (&mut first.workspace(), &mut second.workspace());
    let a = &mut arena;
    match kind {
        0 => count_min(a, &ops, seed, w),
        1 => match size % 4 {
            0 => union_law::<MinimaHll<u64, 8>>(a, &ops, seed, w, o),
            1 => union_law::<ExaLogLog<u64, 8>>(a, &ops, seed, w, o),
            2 => {
                union_law::<SetSketch<u64, 64>>(a, &ops, seed, w, o);
                joint_law(a, &ops, seed, w, o);
            }
            _ => union_law::<QSketch<u64, 64>>(a, &ops, seed, w, o),
        },
        2 => ddsketch(a, &ops, w),
        3 => omni(a, &ops, seed, w, o),
        4 => memento(a, &ops, size, seed, w),
        5 => aeris(a, &ops, size, seed, w),
        6 => breadcrumb(a, &ops, size, seed, w),
        7 => zor(a, &ops, seed, w),
        8 => phobic(a, &ops, seed, w),
        9 => rateless(a, &ops, seed, w),
        _ => graph_sketch(a, &ops, size, seed, w),
    }
}
