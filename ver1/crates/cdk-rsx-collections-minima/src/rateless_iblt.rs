//! Rateless IBLT streams for immutable sets of fixed-width `u64` identities.
//!
//! Implements the alpha=1/2 inverse-CDF mapping and signed XOR/checksum/count
//! peeling of Yang, Gilad and Alizadeh, *Practical Rateless Set Reconciliation*,
//! sections 3–4: <https://arxiv.org/html/2402.02668v3>.
//! The mapping follows the authors' Go reference (MIT), pinned in
//! `rateless_iblt_provenance.md`. This is a rateless symbol sequence, not a fixed
//! table retried at successively larger capacities.
//!
//! Descriptors, partial symbols, heap cursors and peeling progress belong in
//! private root-attached Nyxus Data alongside the shared Minima Root. Payloads
//! use three ordinary Minima FixedVec owners; no provider, workspace, Global
//! allocation or borrowed slice is retained. Exact sorted IDs are imported once
//! before encoding. Versions identify immutable snapshots; changing a snapshot
//! requires a new encoder/session. Transport/authentication is the caller's job.
//!
//! The pinned XXH64 checksum is noncryptographic: success is probabilistic and
//! assumes honest compatible streams and nonadversarial hash inputs. It is not
//! the paper's keyed-SipHash defense. A forged stream can describe a different
//! set; checksums cannot authenticate it. Collision/stalled/capacity outcomes
//! never authorize a replacement snapshot or claim complete recovery.
//!
//! Work budgets count mapping events, cell inspections and state transitions,
//! not instructions. A heap event touches O(log(admitted IDs)) fixed records;
//! the bounded decoder scans its received prefix after each peel. This trades
//! computation for compact persistent state and does not inherit the reference
//! decoder's asymptotic running-time or complete-inventory cost claims. Physical
//! 4 KiB access fees reset each execution; narrow reads are not automatically
//! free. Backend faults after admission trap and rely on IC rollback.

const SOURCE_POLICY: [u8; 32] =
    cdk_rsx_source_policy::source_policy!("rateless_iblt.rs", "indexed.rs");

use crate::hash::{XXH64_POLICY, xxh64};
use crate::{Error, Fixed, FixedVec, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

pub const RATELESS_MAX_ITEMS: u32 = 1_048_576;
pub const RATELESS_MAX_SYMBOLS: u32 = 4_194_304;
pub const RATELESS_MAX_WORK: u32 = 4096;
pub const RATELESS_MAX_IMPORT: usize = 4096;

/// Complete algorithm, fixed encoding, heap and progress interpretation.
pub const RATELESS_IBLT_POLICY: [u8; 32] = crate::contract(
    "MinimaRatelessIblt/u64/alpha-half/reference-mapping/v1",
    &[],
    &[crate::MINIMA_POLICY, SOURCE_POLICY, XXH64_POLICY],
);

/// Fixed-width coded symbol. XOR is its own inverse; counts subtract normally.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodedSymbol {
    pub xor: u64,
    pub checksum: u64,
    pub count: i64,
}
impl Fixed for CodedSymbol {
    const WIDTH: usize = 24;
    const CONTRACT: [u8; 32] = RATELESS_IBLT_POLICY;
    fn encode(&self, out: &mut [u8]) {
        (self.xor, self.checksum, self.count).encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let (xor, checksum, count) = <(u64, u64, i64)>::decode(bytes)?;
        Ok(Self {
            xor,
            checksum,
            count,
        })
    }
}
impl CodedSymbol {
    fn is_zero(self) -> bool {
        self == Self::default()
    }
    fn apply(&mut self, entry: Entry, direction: i64) {
        self.xor ^= entry.0;
        self.checksum ^= entry.1;
        self.count += direction;
    }
}

/// Owned transport DTO. The source count is the exact immutable set size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatelessSymbol {
    pub version: u64,
    pub seed: u64,
    pub index: u32,
    pub source_items: u32,
    pub coded: CodedSymbol,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodeProgress {
    pub work: u32,
    pub symbol: Option<RatelessSymbol>,
}

// ID, checksum, PRNG state, next mapped index, sign. The heap is keyed by .3.
// All fields are encoded as exact eight-byte LE words, without Rust padding.
type Entry = (u64, u64, u64, u64, i64);
type Difference = (u64, i64);
const PRNG_MULTIPLIER: u64 = 0xda94_2042_e4dd_58b5;

fn checksum(id: u64, seed: u64) -> u64 {
    xxh64(&id.to_le_bytes(), seed)
}

fn advance(entry: &mut Entry) {
    entry.2 = entry.2.wrapping_mul(PRNG_MULTIPLIER);
    // Authors' alpha=1/2 approximation. Strictly increasing/saturating indices
    // define zero/rounding/overflow edges absent from the unbounded model.
    // Admitted emitted indices stay <= 2^22, exactly representable in f64.
    let jump = ((entry.3 as f64 + 1.5) * (4_294_967_296.0 / (entry.2 as f64 + 1.0).sqrt() - 1.0))
        .ceil() as u64;
    entry.3 = entry.3.saturating_add(jump.max(1));
}

fn admitted<T: Fixed>(
    values: &FixedVec<T>,
    storage: &dyn Storage,
    w: &mut Workspace<'_>,
) -> Result<()> {
    // Out-of-range access validates authority without fetching payload.
    values.get(storage, values.len(), w).map(|_| ())
}
fn get<T: Fixed>(
    values: &FixedVec<T>,
    storage: &dyn Storage,
    index: u64,
    w: &mut Workspace<'_>,
) -> T {
    values
        .get(storage, index, w)
        .expect("Rateless admitted read")
        .expect("Rateless live index")
}
fn set<T: Fixed>(
    values: &mut FixedVec<T>,
    storage: &mut dyn Storage,
    index: u64,
    value: &T,
    w: &mut Workspace<'_>,
) {
    values
        .set(storage, index, value, w)
        .expect("Rateless admitted write");
}
fn push<T: Fixed>(
    values: &mut FixedVec<T>,
    storage: &mut dyn Storage,
    value: &T,
    w: &mut Workspace<'_>,
) {
    values
        .push(storage, value, w)
        .expect("Rateless admitted append");
}
fn fix_head(
    heap: &mut FixedVec<Entry>,
    storage: &mut dyn Storage,
    value: Entry,
    w: &mut Workspace<'_>,
) {
    let mut at = 0;
    while at * 2 + 1 < heap.len() {
        let left = at * 2 + 1;
        let mut child = left;
        let mut candidate = (0, 0, 0, 0, 0);
        // Siblings are adjacent fixed-width records. Read one covering span
        // when they share a node, rather than consuming first-read eligibility
        // with a separate read for each child. Ties still choose the left.
        heap.scan(
            storage,
            left..(left + 2).min(heap.len()),
            |index, entry| {
                if index == left || entry.3 < candidate.3 {
                    child = index;
                    candidate = entry;
                }
                true
            },
            w,
        )
        .expect("Rateless admitted sibling read");
        if candidate.3 >= value.3 {
            break;
        }
        set(heap, storage, at, &candidate, w);
        at = child;
    }
    set(heap, storage, at, &value, w);
}
fn heap_push(
    heap: &mut FixedVec<Entry>,
    storage: &mut dyn Storage,
    value: Entry,
    w: &mut Workspace<'_>,
) {
    let inserted = heap.len();
    let mut at = inserted;
    push(heap, storage, &value, w);
    while at > 0 {
        let parent = (at - 1) / 2;
        let candidate = get(heap, storage, parent, w);
        if candidate.3 <= value.3 {
            break;
        }
        set(heap, storage, at, &candidate, w);
        at = parent;
    }
    if at != inserted {
        set(heap, storage, at, &value, w);
    }
}
fn budget(work: u32) -> Result<()> {
    if work == 0 || work > RATELESS_MAX_WORK {
        Err(Error::Capacity)
    } else {
        Ok(())
    }
}

/// Move-only rooted encoder. Import batches must be globally strictly sorted.
#[repr(C)]
pub struct RatelessEncoder {
    heap: FixedVec<Entry>,
    version: u64,
    seed: u64,
    last_id: u64,
    pending: CodedSymbol,
    max_items: u32,
    max_symbols: u32,
    index: u32,
    started: bool,
}
// SAFETY: retained FixedVec authority plus inline scalars only.
unsafe impl NyxusData for RatelessEncoder {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}
impl RatelessEncoder {
    pub const CONTRACT: [u8; 32] = RATELESS_IBLT_POLICY;
    pub fn new(
        storage: &mut dyn Storage,
        version: u64,
        seed: u64,
        max_items: u32,
        max_symbols: u32,
    ) -> Result<Self> {
        if max_items > RATELESS_MAX_ITEMS || max_symbols == 0 || max_symbols > RATELESS_MAX_SYMBOLS
        {
            return Err(Error::Capacity);
        }
        Ok(Self {
            heap: FixedVec::new(storage)?,
            version,
            seed,
            last_id: 0,
            pending: CodedSymbol::default(),
            max_items,
            max_symbols,
            index: 0,
            started: false,
        })
    }
    pub fn source_items(&self) -> u32 {
        self.heap.len() as u32
    }
    pub fn next_index(&self) -> u32 {
        self.index
    }
    pub fn allocated_blocks(&self) -> usize {
        self.heap.block_count()
    }

    /// Preflight an entire bounded batch before appending. Duplicate IDs reject;
    /// source identities must include any application content/version identity.
    pub fn add_sorted(
        &mut self,
        storage: &mut dyn Storage,
        ids: &[u64],
        w: &mut Workspace<'_>,
    ) -> Result<()> {
        if self.started {
            return Err(Error::InvalidInput("Rateless snapshot already sealed"));
        }
        if ids.len() > RATELESS_MAX_IMPORT
            || ids.len() as u64 + self.heap.len() > u64::from(self.max_items)
        {
            return Err(Error::Capacity);
        }
        if ids.windows(2).any(|p| p[0] >= p[1])
            || (!self.heap.is_empty() && ids.first().is_some_and(|id| *id <= self.last_id))
        {
            return Err(Error::InvalidInput("Rateless IDs must be strictly sorted"));
        }
        admitted(&self.heap, storage, w)?;
        if ids.len() == 1 {
            let id = ids[0];
            let hash = checksum(id, self.seed);
            push(&mut self.heap, storage, &(id, hash, hash, 0, 1), w);
        } else if !ids.is_empty() {
            // Before sealing every mapped index is zero, so contiguous import
            // preserves exactly the scalar heap order. Bounded transient typed
            // scratch lets FixedVec encode one span instead of one write/ID.
            let mut entries = [(0, 0, 0, 0, 0); 32];
            for chunk in ids.chunks(entries.len()) {
                for (&id, entry) in chunk.iter().zip(&mut entries) {
                    let hash = checksum(id, self.seed);
                    *entry = (id, hash, hash, 0, 1);
                }
                self.heap
                    .extend_from_slice(storage, &entries[..chunk.len()], w)
                    .expect("Rateless admitted import");
            }
        }
        if let Some(&id) = ids.last() {
            self.last_id = id;
        }
        Ok(())
    }

    /// Emit at most one next symbol. At most `max_work` source mappings are
    /// consumed; an unfinished partial symbol is retained for the next call.
    /// Empty gaps emit a zero symbol without scanning the source inventory.
    pub fn next(
        &mut self,
        storage: &mut dyn Storage,
        max_work: u32,
        w: &mut Workspace<'_>,
    ) -> Result<EncodeProgress> {
        budget(max_work)?;
        if self.index >= self.max_symbols {
            return Err(Error::Capacity);
        }
        admitted(&self.heap, storage, w)?;
        self.started = true;
        let mut work = 0;
        loop {
            let head = if self.heap.is_empty() {
                None
            } else {
                Some(get(&self.heap, storage, 0, w))
            };
            if head.is_none_or(|e| e.3 != u64::from(self.index)) {
                let symbol = RatelessSymbol {
                    version: self.version,
                    seed: self.seed,
                    index: self.index,
                    source_items: self.source_items(),
                    coded: self.pending,
                };
                self.pending = CodedSymbol::default();
                self.index += 1;
                return Ok(EncodeProgress {
                    work,
                    symbol: Some(symbol),
                });
            }
            if work == max_work {
                return Ok(EncodeProgress { work, symbol: None });
            }
            let mut entry = head.unwrap();
            self.pending.apply(entry, 1);
            advance(&mut entry);
            fix_head(&mut self.heap, storage, entry, w);
            work += 1;
        }
    }
}

/// Bounds and immutable snapshot identities admitted before creating a decoder.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeConfig {
    pub source_version: u64,
    pub target_version: u64,
    pub seed: u64,
    pub source_items: u32,
    pub target_items: u32,
    pub max_symbols: u32,
    pub max_differences: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecodeStatus {
    AwaitingSymbol,
    Working,
    Complete,
    SymbolLimit,
    DifferenceLimit,
    InvalidStream,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeProgress {
    pub work: u32,
    pub status: DecodeStatus,
    pub received: u32,
    pub recovered: u32,
}
const WAIT: u8 = 0;
const STRIP: u8 = 1;
const SCAN: u8 = 2;
const VERIFY: u8 = 3;
const PEEL: u8 = 4;
const COMPLETE: u8 = 5;
const SYMBOL_LIMIT: u8 = 6;
const DIFFERENCE_LIMIT: u8 = 7;
const INVALID: u8 = 8;

/// Persistent incremental peeling session. Supply paired source/target symbols
/// in exact sequence from encoders sealed to the configured snapshots. Reading
/// signed differences is allowed only after Complete. `+1` means source-only;
/// `-1` means target-only. Incomplete sessions retain their original identities.
#[repr(C)]
pub struct RatelessDecoder {
    cells: FixedVec<CodedSymbol>,
    future: FixedVec<Entry>,
    differences: FixedVec<Difference>,
    config: DecodeConfig,
    pending: CodedSymbol,
    active: Entry,
    scan: u64,
    positive: u32,
    negative: u32,
    phase: u8,
    nonzero: bool,
}
// SAFETY: three owning retained FixedVecs and complete inline progress/config.
// No Global-owned storage, workspace, provider or callback crosses a call.
unsafe impl NyxusData for RatelessDecoder {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}
impl RatelessDecoder {
    pub const CONTRACT: [u8; 32] = RATELESS_IBLT_POLICY;
    pub fn new(storage: &mut dyn Storage, config: DecodeConfig) -> Result<Self> {
        let total = config.source_items.saturating_add(config.target_items);
        if config.source_items > RATELESS_MAX_ITEMS
            || config.target_items > RATELESS_MAX_ITEMS
            || config.max_symbols == 0
            || config.max_symbols > RATELESS_MAX_SYMBOLS
            || config.max_differences > total
        {
            return Err(Error::Capacity);
        }
        Ok(Self {
            cells: FixedVec::new(storage)?,
            future: FixedVec::new(storage)?,
            differences: FixedVec::new(storage)?,
            config,
            pending: CodedSymbol::default(),
            active: (0, 0, 0, 0, 0),
            scan: 0,
            positive: 0,
            negative: 0,
            phase: WAIT,
            nonzero: false,
        })
    }
    pub fn config(&self) -> DecodeConfig {
        self.config
    }
    pub fn received(&self) -> u32 {
        self.cells.len() as u32
    }
    pub fn recovered(&self) -> u32 {
        self.differences.len() as u32
    }
    pub fn allocated_blocks(&self) -> usize {
        self.cells.block_count() + self.future.block_count() + self.differences.block_count()
    }
    pub fn status(&self) -> DecodeStatus {
        match self.phase {
            WAIT => DecodeStatus::AwaitingSymbol,
            COMPLETE => DecodeStatus::Complete,
            SYMBOL_LIMIT => DecodeStatus::SymbolLimit,
            DIFFERENCE_LIMIT => DecodeStatus::DifferenceLimit,
            INVALID => DecodeStatus::InvalidStream,
            _ => DecodeStatus::Working,
        }
    }
    fn validate(&self, storage: &dyn Storage, w: &mut Workspace<'_>) -> Result<()> {
        admitted(&self.cells, storage, w)?;
        admitted(&self.future, storage, w)?;
        admitted(&self.differences, storage, w)
    }

    /// Admit one paired symbol without unbounded decoding. Metadata/count/bounds
    /// rejections leave the session unchanged. Finish advance() before feeding
    /// another symbol; neither side's inventory is provided to the decoder.
    pub fn feed(
        &mut self,
        storage: &dyn Storage,
        source: RatelessSymbol,
        target: RatelessSymbol,
        w: &mut Workspace<'_>,
    ) -> Result<()> {
        if self.phase != WAIT {
            return Err(Error::InvalidInput(
                "Rateless decoder is not awaiting a symbol",
            ));
        }
        if self.received() >= self.config.max_symbols {
            return Err(Error::Capacity);
        }
        for (symbol, version, items) in [
            (source, self.config.source_version, self.config.source_items),
            (target, self.config.target_version, self.config.target_items),
        ] {
            if symbol.version != version
                || symbol.seed != self.config.seed
                || symbol.index != self.received()
                || symbol.source_items != items
                || symbol.coded.count < 0
                || symbol.coded.count > i64::from(items)
                || (symbol.index == 0 && symbol.coded.count != i64::from(items))
                || (symbol.coded.count == 0 && !symbol.coded.is_zero())
            {
                return Err(Error::InvalidInput("Rateless incompatible symbol"));
            }
        }
        self.validate(storage, w)?;
        self.pending = CodedSymbol {
            xor: source.coded.xor ^ target.coded.xor,
            checksum: source.coded.checksum ^ target.coded.checksum,
            count: source.coded.count - target.coded.count,
        };
        self.phase = STRIP;
        Ok(())
    }

    /// Perform bounded persistent progress. Each work unit is one mapping event,
    /// one inspected record or one phase transition. Heap repair has at most 21
    /// levels (admitted at most 2,097,152 differences). Allocation/zeroing remains
    /// additional real work; at most one append occurs in a work unit.
    pub fn advance(
        &mut self,
        storage: &mut dyn Storage,
        max_work: u32,
        w: &mut Workspace<'_>,
    ) -> Result<DecodeProgress> {
        budget(max_work)?;
        self.validate(storage, w)?;
        let mut work = 0;
        while work < max_work && matches!(self.phase, STRIP | SCAN | VERIFY | PEEL) {
            work += 1;
            match self.phase {
                STRIP => {
                    let head = if self.future.is_empty() {
                        None
                    } else {
                        Some(get(&self.future, storage, 0, w))
                    };
                    if let Some(mut entry) = head.filter(|e| e.3 == self.cells.len()) {
                        self.pending.apply(entry, -entry.4);
                        if !self.valid_count(self.pending) {
                            self.phase = INVALID;
                            continue;
                        }
                        advance(&mut entry);
                        fix_head(&mut self.future, storage, entry, w);
                    } else {
                        push(&mut self.cells, storage, &self.pending, w);
                        self.scan = 0;
                        self.nonzero = false;
                        self.phase = SCAN;
                    }
                }
                SCAN => {
                    if self.scan == self.cells.len() {
                        self.phase = if !self.nonzero {
                            if i64::from(self.positive) - i64::from(self.negative)
                                == i64::from(self.config.source_items)
                                    - i64::from(self.config.target_items)
                            {
                                COMPLETE
                            } else {
                                INVALID
                            }
                        } else if self.received() == self.config.max_symbols {
                            SYMBOL_LIMIT
                        } else {
                            WAIT
                        };
                        continue;
                    }
                    let cell = get(&self.cells, storage, self.scan, w);
                    self.scan += 1;
                    if cell.is_zero() {
                        continue;
                    }
                    self.nonzero = true;
                    if (cell.count == 1 || cell.count == -1)
                        && checksum(cell.xor, self.config.seed) == cell.checksum
                    {
                        if self.recovered() == self.config.max_differences {
                            self.phase = DIFFERENCE_LIMIT;
                            continue;
                        }
                        if (cell.count == 1 && self.positive == self.config.source_items)
                            || (cell.count == -1 && self.negative == self.config.target_items)
                        {
                            self.phase = INVALID;
                            continue;
                        }
                        self.active = (cell.xor, cell.checksum, cell.checksum, 0, cell.count);
                        self.scan = 0;
                        self.phase = VERIFY;
                    }
                }
                VERIFY => {
                    if self.scan < self.differences.len() {
                        if get(&self.differences, storage, self.scan, w).0 == self.active.0 {
                            self.phase = INVALID;
                        }
                        self.scan += 1;
                    } else {
                        push(
                            &mut self.differences,
                            storage,
                            &(self.active.0, self.active.4),
                            w,
                        );
                        if self.active.4 == 1 {
                            self.positive += 1;
                        } else {
                            self.negative += 1;
                        }
                        self.phase = PEEL;
                    }
                }
                PEEL => {
                    if self.active.3 < self.cells.len() {
                        let mut cell = get(&self.cells, storage, self.active.3, w);
                        cell.apply(self.active, -self.active.4);
                        if !self.valid_count(cell) {
                            self.phase = INVALID;
                            continue;
                        }
                        set(&mut self.cells, storage, self.active.3, &cell, w);
                        advance(&mut self.active);
                    } else {
                        heap_push(&mut self.future, storage, self.active, w);
                        self.scan = 0;
                        self.nonzero = false;
                        self.phase = SCAN;
                    }
                }
                _ => unreachable!(),
            }
        }
        Ok(DecodeProgress {
            work,
            status: self.status(),
            received: self.received(),
            recovered: self.recovered(),
        })
    }
    fn valid_count(&self, cell: CodedSymbol) -> bool {
        cell.count.unsigned_abs()
            <= u64::from(self.config.source_items) + u64::from(self.config.target_items)
    }

    /// Complete signed difference only. Each result reads exactly 16 bytes;
    /// callers bound output by requesting a bounded range of indices.
    pub fn difference(
        &self,
        storage: &dyn Storage,
        index: u32,
        w: &mut Workspace<'_>,
    ) -> Result<Option<(u64, i64)>> {
        if self.phase != COMPLETE {
            return Err(Error::InvalidInput("Rateless difference is incomplete"));
        }
        self.differences.get(storage, u64::from(index), w)
    }
}

#[cfg(test)]
#[path = "rateless_iblt_tests.rs"]
mod tests;
