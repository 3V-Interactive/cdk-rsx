//! OmniSketch S1, the published append-only cash-register variant.
//!
//! Configured attributes each own a ROWS x WIDTH Count-Min array. A cell stores
//! its record count and the SAMPLES smallest common record-id hashes. Queries
//! select equality predicates on any subset of these attributes, intersect all
//! selected cell samples, and use Section 3.2 / equation (4)'s n_max/B scaling.
//! When n_max<B all selected streams are unsampled, so the scaling is one.
//!
//! Each append must have a fresh globally unique record identity with immutable
//! attributes. Repeated IDs, mutable rows and deletions are outside this S1
//! model; there is no claim of S2's bounded-delete support or range predicates.
//! Merge requires disjoint record identities. The sketch cannot verify those
//! assumptions without retaining the original stream.
//!
//! Each fixed cell contains its header and sorted u64 signatures. Complete cells
//! are packed into aligned 4 KiB nodes without crossing a node boundary;
//! collection-owned stable allocation uses whole exclusive 64 KiB blocks.
//! The retained descriptor stores no ordinary
//! Vec/String or provider. Updates and queries use borrowed workspace last;
//! queries / merge also use at most SAMPLES*8 bytes of bounded stack scratch.
//! See `omni_sketch_provenance.md` for precise scope and primary sources.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("omni_sketch.rs");

use crate::hash::{XXH64_POLICY, Xxh64Word, hash_key};
use crate::{Collection, CollectionId, Error, FixedKey, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;
use core::marker::PhantomData;

const HEADER: usize = 16;
const MAX_SELECTED: usize = 64;

/// One equality predicate. Each configured attribute may occur at most once in
/// a query. An empty predicate slice counts the entire append stream exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OmniPredicate<V> {
    pub attribute: usize,
    pub value: V,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OmniUpdate {
    pub cells_read: u32,
    pub cells_written: u32,
    pub samples_changed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OmniEstimate {
    pub estimate: f64,
    pub intersection_samples: u32,
    pub max_cell_count: u64,
    pub sampled: bool,
    /// Logical selected cells, each inspected once. Packed cells can share one
    /// provider read without changing this count.
    pub cells_read: u32,
}

/// S1 retained owner. ATTRS<=8, ROWS<=8, WIDTH<=256, SAMPLES<=510 and
/// ATTRS*ROWS*WIDTH<=4096 provide fixed work / stable-payload bounds.
/// The default geometry for three attributes uses 96 nodes / 6 whole blocks.
///
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, omni_sketch::OmniSketch};
/// use cdk_rsx_platform::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let _ = OmniSketch::<u64,u64,3,3,32,511>::new(&mut arena, 0);
/// ```
#[repr(C)]
pub struct OmniSketch<
    K: FixedKey,
    V: FixedKey,
    const ATTRS: usize,
    const ROWS: usize = 3,
    const WIDTH: usize = 32,
    const SAMPLES: usize = 128,
> {
    collection: Collection,
    seed: u64,
    count: u64,
    types: PhantomData<fn() -> (K, V)>,
}
// SAFETY: Collection and inline scalars are the complete retained graph.
// PhantomData owns no K or V. No provider, borrowed bytes or ordinary Vec exists.
unsafe impl<
    K: FixedKey,
    V: FixedKey,
    const A: usize,
    const R: usize,
    const W: usize,
    const B: usize,
> NyxusData for OmniSketch<K, V, A, R, W, B>
{
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<K: FixedKey, V: FixedKey, const A: usize, const R: usize, const W: usize, const B: usize>
    OmniSketch<K, V, A, R, W, B>
{
    pub const CELL_COUNT: usize = {
        assert!(A >= 1 && A <= 8, "OmniSketch attributes must be in 1..=8");
        assert!(R >= 1 && R <= 8, "OmniSketch rows must be in 1..=8");
        assert!(W >= 1 && W <= 256, "OmniSketch width must be in 1..=256");
        assert!(
            B >= 2 && HEADER + B * 8 <= NODE_BYTES,
            "OmniSketch samples must be in 2..=510"
        );
        assert!(A * R * W <= 4096, "OmniSketch exceeds 4096 cells");
        A * R * W
    };
    /// Fixed cell span, including all possible samples. The checked geometry
    /// guarantees at least one complete cell fits in each logical node.
    pub const CELL_BYTES: usize = {
        let _ = Self::CELL_COUNT;
        HEADER + B * 8
    };
    pub const CELLS_PER_NODE: usize = NODE_BYTES / Self::CELL_BYTES;
    pub const NODE_COUNT: usize = Self::CELL_COUNT.div_ceil(Self::CELLS_PER_NODE);
    pub const CONTRACT: [u8; 32] = crate::contract(
        "MinimaOmniSketch/S1/AppendOnly/EqualityConjunction/DisjointMerge/v1",
        &["4KiB-node/complete-packed-cells/LE-count-u64,len-u32,pad4,sorted-u64-samples/bottomB"],
        &[
            SOURCE_POLICY,
            K::CONTRACT,
            V::CONTRACT,
            XXH64_POLICY,
            crate::MINIMA_POLICY,
            crate::width_contract("omni-attributes", A, &[]),
            crate::width_contract("omni-rows", R, &[]),
            crate::width_contract("omni-width", W, &[]),
            crate::width_contract("omni-samples", B, &[]),
            crate::width_contract("omni-cell-count", Self::CELL_COUNT, &[]),
            crate::width_contract("omni-cell-bytes", Self::CELL_BYTES, &[]),
            crate::width_contract("omni-cells-per-node", Self::CELLS_PER_NODE, &[]),
            crate::width_contract("omni-node-count", Self::NODE_COUNT, &[]),
        ],
    );

    pub fn new(storage: &mut dyn Storage, seed: u64) -> Result<Self> {
        const {
            assert!(A >= 1 && A <= 8, "OmniSketch attributes must be in 1..=8");
            assert!(R >= 1 && R <= 8, "OmniSketch rows must be in 1..=8");
            assert!(W >= 1 && W <= 256, "OmniSketch width must be in 1..=256");
            assert!(
                B >= 2 && HEADER + B * 8 <= NODE_BYTES,
                "OmniSketch samples must be in 2..=510"
            );
            assert!(A * R * W <= 4096, "OmniSketch exceeds 4096 cells");
            assert!(
                K::WIDTH <= NODE_BYTES && V::WIDTH <= NODE_BYTES,
                "OmniSketch fixed key exceeds workspace"
            );
        }
        Ok(Self {
            collection: Collection::new(storage)?,
            seed,
            count: 0,
            types: PhantomData,
        })
    }
    pub const fn identity(&self) -> CollectionId {
        self.collection.identity()
    }
    pub const fn seed(&self) -> u64 {
        self.seed
    }
    pub const fn count(&self) -> u64 {
        self.count
    }
    pub fn allocated_blocks(&self) -> usize {
        self.collection.block_count()
    }

    /// Append one fresh record. The caller must never reuse its identity or
    /// change its attributes. Total count overflow rejects before allocation or
    /// writes; each cell count is bounded by that total, so cannot overflow.
    pub fn append(
        &mut self,
        storage: &mut dyn Storage,
        record_id: &K,
        attributes: &[V; A],
        workspace: &mut Workspace<'_>,
    ) -> Result<OmniUpdate> {
        self.collection.validate(storage)?;
        let next_count = self.count.checked_add(1).ok_or(Error::Overflow)?;
        let record_hash = hash_key(record_id, self.seed ^ 0x4f6d_6e69_5361_6d70, workspace);
        let mut cells = [0u64; MAX_SELECTED];
        for (attribute, value) in attributes.iter().enumerate() {
            let hash = Xxh64Word::new(hash_key(
                value,
                self.seed ^ 0x4f6d_6e69_4174_7472,
                workspace,
            ));
            for row in 0..R {
                cells[attribute * R + row] = Self::cell(&hash, attribute, row, self.seed);
            }
        }
        // Allocation failures are physical mutation faults, not normal business
        // rejection after a prefix of the fixed directory has been installed.
        self.collection
            .ensure_nodes(storage, Self::NODE_COUNT as u64)
            .expect("OmniSketch admitted payload allocation");
        let mut stats = OmniUpdate::default();
        for &cell in &cells[..A * R] {
            self.collection
                .read_at(
                    storage,
                    Self::cell_offset(cell),
                    &mut workspace.bytes_mut()[..Self::CELL_BYTES],
                )
                .expect("OmniSketch admitted append read");
            let (count, len) = self
                .header(workspace.bytes())
                .expect("OmniSketch admitted cell header");
            stats.cells_read += 1;
            let bytes = workspace.bytes_mut();
            let write_len = if insert_sample::<B>(bytes, len, record_hash) {
                stats.samples_changed += 1;
                HEADER + (len + 1).min(B) * 8
            } else {
                8
            };
            bytes[..8].copy_from_slice(&(count + 1).to_le_bytes());
            self.collection
                .write_at(
                    storage,
                    Self::cell_offset(cell),
                    &workspace.bytes()[..write_len],
                )
                .expect("OmniSketch admitted append write");
            stats.cells_written += 1;
        }
        self.count = next_count;
        Ok(stats)
    }

    /// Estimate a conjunction over any configured subset of attributes. This
    /// is a statistical estimate, not a membership oracle or exact row query.
    /// Small intersections can have high relative error even with large B.
    pub fn query(
        &self,
        storage: &dyn Storage,
        predicates: &[OmniPredicate<V>],
        workspace: &mut Workspace<'_>,
    ) -> Result<OmniEstimate> {
        if predicates.len() > A {
            return Err(Error::Capacity);
        }
        let mut seen = 0u16;
        for predicate in predicates {
            if predicate.attribute >= A || seen & (1 << predicate.attribute) != 0 {
                return Err(Error::InvalidInput(
                    "OmniSketch predicate attribute missing or repeated",
                ));
            }
            seen |= 1 << predicate.attribute;
        }
        self.collection.validate(storage)?;
        if predicates.is_empty() || self.count == 0 {
            return Ok(OmniEstimate {
                estimate: if predicates.is_empty() {
                    self.count as f64
                } else {
                    0.0
                },
                intersection_samples: 0,
                max_cell_count: self.count,
                sampled: false,
                cells_read: 0,
            });
        }
        let selected = predicates.len() * R;
        let mut cells = [0u64; MAX_SELECTED];
        for (index, predicate) in predicates.iter().enumerate() {
            let hash = Xxh64Word::new(hash_key(
                &predicate.value,
                self.seed ^ 0x4f6d_6e69_4174_7472,
                workspace,
            ));
            for row in 0..R {
                cells[index * R + row] = Self::cell(&hash, predicate.attribute, row, self.seed);
            }
        }
        // Valid predicates select distinct attribute/row cells. Sorting is
        // needed only when packed cells can share a logical source node;
        // bottom-B intersection and maximum count are independent of order.
        if Self::CELLS_PER_NODE > 1 {
            cells[..selected].sort_unstable();
        }
        let mut max_count = 0;
        let mut candidates = [0u64; B];
        let mut len = 0;
        let mut start = 0;
        while start < selected {
            let node = cells[start] / Self::CELLS_PER_NODE as u64;
            let mut end = start + 1;
            while end < selected && cells[end] / Self::CELLS_PER_NODE as u64 == node {
                end += 1;
            }
            let at = Self::cell_offset(cells[start]);
            let used = (Self::cell_offset(cells[end - 1]) - at) as usize + Self::CELL_BYTES;
            // Read the bounding complete-cell span once. Its source stays in
            // one logical node, preserving first-read eligibility when that
            // node was untouched. Unselected cells in a gap are not decoded.
            self.collection
                .read_at(storage, at, &mut workspace.bytes_mut()[..used])?;
            for (index, &cell) in cells[start..end].iter().enumerate() {
                let offset = (Self::cell_offset(cell) - at) as usize;
                let bytes = &workspace.bytes()[offset..offset + Self::CELL_BYTES];
                let (count, other_len) = self.header(bytes)?;
                max_count = max_count.max(count);
                if start == 0 && index == 0 {
                    len = other_len;
                    for (index, candidate) in candidates[..len].iter_mut().enumerate() {
                        *candidate = sample(bytes, index);
                    }
                } else if len != 0 {
                    let (mut a, mut b, mut write) = (0, 0, 0);
                    while a < len && b < other_len {
                        match candidates[a].cmp(&sample(bytes, b)) {
                            core::cmp::Ordering::Less => a += 1,
                            core::cmp::Ordering::Greater => b += 1,
                            core::cmp::Ordering::Equal => {
                                candidates[write] = candidates[a];
                                write += 1;
                                a += 1;
                                b += 1;
                            }
                        }
                    }
                    len = write;
                }
            }
            start = end;
        }
        let scale = (max_count as f64 / B as f64).max(1.0);
        Ok(OmniEstimate {
            estimate: len as f64 * scale,
            intersection_samples: len as u32,
            max_cell_count: max_count,
            sampled: max_count > B as u64,
            cells_read: selected as u32,
        })
    }

    /// Merge S1 summaries of disjoint record streams. Disjointness is a caller
    /// precondition; the bounded sample cannot verify global record identity.
    /// All config/seed/authority checks and count overflow precede mutation.
    pub fn merge_disjoint<
        QK: FixedKey,
        QV: FixedKey,
        const QA: usize,
        const QR: usize,
        const QW: usize,
        const QB: usize,
    >(
        &mut self,
        storage: &mut dyn Storage,
        other: &OmniSketch<QK, QV, QA, QR, QW, QB>,
        other_workspace: &mut Workspace<'_>,
        workspace: &mut Workspace<'_>,
    ) -> Result<OmniUpdate> {
        if Self::CONTRACT != OmniSketch::<QK, QV, QA, QR, QW, QB>::CONTRACT
            || self.seed != other.seed
        {
            return Err(Error::InvalidInput(
                "incompatible OmniSketch contract or seed",
            ));
        }
        self.collection.validate(storage)?;
        other.collection.validate(storage)?;
        let next_count = self.count.checked_add(other.count).ok_or(Error::Overflow)?;
        let mut stats = OmniUpdate::default();
        if other.count == 0 {
            return Ok(stats);
        }
        self.collection
            .ensure_nodes(storage, Self::NODE_COUNT as u64)
            .expect("OmniSketch admitted merge allocation");
        let mut merged = [0u64; B];
        for cell in 0..Self::CELL_COUNT {
            self.collection
                .read_at(
                    storage,
                    Self::cell_offset(cell as u64),
                    &mut workspace.bytes_mut()[..Self::CELL_BYTES],
                )
                .expect("OmniSketch admitted merge destination read");
            other
                .collection
                .read_at(
                    storage,
                    Self::cell_offset(cell as u64),
                    &mut other_workspace.bytes_mut()[..Self::CELL_BYTES],
                )
                .expect("OmniSketch admitted merge source read");
            let source = other_workspace.bytes();
            let (a_count, a_len) = self
                .header(workspace.bytes())
                .expect("OmniSketch admitted destination header");
            let (b_count, b_len) = other
                .header(source)
                .expect("OmniSketch admitted source header");
            stats.cells_read += 2;
            if b_count == 0 {
                continue;
            }
            let (mut a, mut b, mut len) = (0, 0, 0);
            while len < B && (a < a_len || b < b_len) {
                let value = if b == b_len
                    || (a < a_len && sample(workspace.bytes(), a) < sample(source, b))
                {
                    let value = sample(workspace.bytes(), a);
                    a += 1;
                    value
                } else if a == a_len || sample(source, b) < sample(workspace.bytes(), a) {
                    let value = sample(source, b);
                    b += 1;
                    value
                } else {
                    let value = sample(source, b);
                    a += 1;
                    b += 1;
                    value
                };
                merged[len] = value;
                len += 1;
            }
            let bytes = workspace.bytes_mut();
            bytes[..8].copy_from_slice(&(a_count + b_count).to_le_bytes());
            bytes[8..12].copy_from_slice(&(len as u32).to_le_bytes());
            for (index, value) in merged[..len].iter().enumerate() {
                set_sample(bytes, index, *value);
            }
            self.collection
                .write_at(
                    storage,
                    Self::cell_offset(cell as u64),
                    &workspace.bytes()[..HEADER + len * 8],
                )
                .expect("OmniSketch admitted merge write");
            stats.cells_written += 1;
            stats.samples_changed += 1;
        }
        self.count = next_count;
        Ok(stats)
    }

    pub fn clear(&mut self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.truncate_nodes(storage, 0)?;
        self.count = 0;
        Ok(())
    }
    fn cell(value_hash: &Xxh64Word, attribute: usize, row: usize, seed: u64) -> u64 {
        let domain = (attribute * R + row) as u64;
        let hash = value_hash
            .hash(seed ^ 0x4f6d_6e69_4365_6c6c ^ domain.wrapping_mul(0x9e37_79b1_85eb_ca87));
        ((attribute * R + row) * W + (hash % W as u64) as usize) as u64
    }
    fn cell_offset(cell: u64) -> u64 {
        cell / Self::CELLS_PER_NODE as u64 * NODE_BYTES as u64
            + cell % Self::CELLS_PER_NODE as u64 * Self::CELL_BYTES as u64
    }
    fn header(&self, bytes: &[u8]) -> Result<(u64, usize)> {
        let count = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        if count > self.count || len > B || len as u64 > count || (count == 0) != (len == 0) {
            return Err(Error::Corrupt("OmniSketch cell count or sample length"));
        }
        Ok((count, len))
    }
}

fn sample(bytes: &[u8], index: usize) -> u64 {
    let at = HEADER + index * 8;
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}
fn set_sample(bytes: &mut [u8; NODE_BYTES], index: usize, value: u64) {
    let at = HEADER + index * 8;
    bytes[at..at + 8].copy_from_slice(&value.to_le_bytes());
}
fn insert_sample<const B: usize>(bytes: &mut [u8; NODE_BYTES], len: usize, hash: u64) -> bool {
    let (mut low, mut high) = (0, len);
    while low < high {
        let mid = (low + high) / 2;
        if sample(bytes, mid) < hash {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    if low < len && sample(bytes, low) == hash {
        return false;
    }
    if low >= B {
        return false;
    }
    let next_len = (len + 1).min(B);
    bytes.copy_within(
        HEADER + low * 8..HEADER + (next_len - 1) * 8,
        HEADER + (low + 1) * 8,
    );
    set_sample(bytes, low, hash);
    bytes[8..12].copy_from_slice(&(next_len as u32).to_le_bytes());
    true
}

#[cfg(test)]
#[path = "omni_sketch_tests.rs"]
mod tests;
