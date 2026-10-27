//! Exact membership for a bounded, reasonably dense `u64` identifier domain.
//!
//! The fixed layout has one bit per ID, least-significant bit first in each
//! byte. A 4 KiB node covers 32,768 consecutive IDs; there are no node headers
//! or per-ID lengths. The retained owner stores the exclusive upper ID bound
//! and exact cardinality. An empty set owns no stable blocks. Inserting a high
//! ID allocates and zeroes every preceding block: space is **O(highest inserted
//! ID)**, rounded to whole exclusive 64 KiB blocks, even for a very sparse set.
//! Removing an ID does not reclaim the preceding address space.
//!
//! Use this representation for dense IDs with a useful, finite bound. It is not
//! a replacement for a set of arbitrary sparse `u64` keys. All stable access
//! borrows the caller's reusable workspace; no cache or scratch is retained.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("bitmap_set.rs");

use crate::{Collection, Error, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

/// Number of consecutive identifiers stored by one aligned node.
pub const BITS_PER_NODE: u64 = NODE_BYTES as u64 * 8;

/// Fixed layout and interpretation input for an owning memory contract.
pub const BITMAP_SET_POLICY: [u8; 32] = crate::contract(
    "MinimaBitmapSet/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY],
);

/// A move-only exact set for IDs in `0..id_bound`.
#[repr(C)]
pub struct BitmapSet {
    nodes: Collection,
    id_bound: u64,
    count: u64,
}

// SAFETY: Collection owns only its admitted retained directory/authority. The
// remaining fields are inline integers; no decoded/transient data is retained.
// BITMAP_SET_POLICY pins this descriptor's fixed encoding and interpretation.
unsafe impl NyxusData for BitmapSet {
    const __NYXUS_POLICY: [u8; 32] = BITMAP_SET_POLICY;
}

/// A bounded range result. Resume with `next..end` when `next` is present.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangePage {
    pub written: usize,
    pub nodes_read: usize,
    /// The first ID not yet examined. `None` means the range is exhausted.
    pub next: Option<u64>,
}

impl BitmapSet {
    /// Construct an empty set without allocating a stable block.
    ///
    /// `id_bound` is exclusive. A zero bound is a valid permanently empty set;
    /// `u64::MAX` as the bound admits IDs through `u64::MAX - 1`.
    pub fn new(storage: &mut dyn Storage, id_bound: u64) -> Result<Self> {
        Ok(Self {
            nodes: Collection::new(storage)?,
            id_bound,
            count: 0,
        })
    }

    /// Exact cardinality from the retained descriptor, without a stable read.
    pub fn len(&self) -> u64 {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn id_bound(&self) -> u64 {
        self.id_bound
    }

    /// Whole exclusive stable blocks currently owned by this set.
    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }

    /// One one-byte fetch for an allocated ID; out-of-domain IDs are absent.
    /// The rooted owner/generation is validated even when no fetch is needed.
    pub fn contains(
        &self,
        storage: &dyn Storage,
        id: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        let node = id / BITS_PER_NODE;
        if id >= self.id_bound || node >= self.nodes.node_capacity() {
            self.nodes.validate(storage)?;
            return Ok(false);
        }
        let bytes = &mut workspace.bytes_mut()[..1];
        self.nodes.read_at(storage, id / 8, bytes)?;
        Ok(bytes[0] & (1u8 << (id % 8)) != 0)
    }

    /// Insert an ID, returning whether it was newly present.
    ///
    /// Bounds are checked before allocation or mutation. A changed bit writes
    /// exactly one byte after fetching that byte once. Growing to a high
    /// ID also zero-initializes all preceding whole collection blocks.
    pub fn insert(
        &mut self,
        storage: &mut dyn Storage,
        id: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if id >= self.id_bound {
            self.nodes.validate(storage)?;
            return Err(Error::Bounds);
        }
        let node = id / BITS_PER_NODE;
        let allocated = node < self.nodes.node_capacity();
        if !allocated {
            self.nodes.ensure_nodes(storage, node + 1)?;
        }
        let before = if allocated {
            let bytes = &mut workspace.bytes_mut()[..1];
            self.nodes.read_at(storage, id / 8, bytes)?;
            bytes[0]
        } else {
            // node_capacity counts complete owned blocks. Crossing that bound
            // acquired a whole initialized-zero block, not merely a previously
            // used logical node within an already owned block.
            0
        };
        let mask = 1u8 << (id % 8);
        if before & mask != 0 {
            return Ok(false);
        }
        let changed = before | mask;
        self.nodes.write_at(storage, id / 8, &[changed])?;
        // count <= id_bound and this bit was previously absent, so increment
        // cannot overflow even at the largest representable exclusive bound.
        self.count += 1;
        Ok(true)
    }

    /// Remove an ID, returning whether it had been present.
    /// Out-of-domain and never-allocated IDs are absent and cause no fetch.
    pub fn remove(
        &mut self,
        storage: &mut dyn Storage,
        id: u64,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        let node = id / BITS_PER_NODE;
        if id >= self.id_bound || node >= self.nodes.node_capacity() {
            self.nodes.validate(storage)?;
            return Ok(false);
        }
        let bytes = &mut workspace.bytes_mut()[..1];
        self.nodes.read_at(storage, id / 8, bytes)?;
        let mask = 1u8 << (id % 8);
        if bytes[0] & mask == 0 {
            return Ok(false);
        }
        let changed = bytes[0] & !mask;
        self.nodes.write_at(storage, id / 8, &[changed])?;
        self.count -= 1;
        Ok(true)
    }

    /// Insert nondecreasing IDs, returning the number newly present.
    /// Duplicates have the same effect as repeated scalar insertion. Ordering
    /// and bounds reject before allocation or mutation. Each already allocated
    /// node group is fetched once; fresh blocks start from known zero bytes.
    /// Only consecutive changed bytes share a write, with no untouched gaps.
    /// Provider failures during mutation abort the execution for IC rollback.
    pub fn insert_grouped(
        &mut self,
        storage: &mut dyn Storage,
        ids: &[u64],
        workspace: &mut Workspace,
    ) -> Result<u64> {
        self.change_grouped::<true>(storage, ids, workspace)
    }

    /// Remove nondecreasing IDs, returning the number previously present.
    /// Duplicates remove a bit once. Out-of-domain and unallocated IDs are
    /// absent. The read/write spans and failure contract match insert_grouped;
    /// removal never allocates or reclaims stable blocks.
    pub fn remove_grouped(
        &mut self,
        storage: &mut dyn Storage,
        ids: &[u64],
        workspace: &mut Workspace,
    ) -> Result<u64> {
        self.change_grouped::<false>(storage, ids, workspace)
    }

    fn change_grouped<const INSERT: bool>(
        &mut self,
        storage: &mut dyn Storage,
        ids: &[u64],
        workspace: &mut Workspace,
    ) -> Result<u64> {
        if ids.windows(2).any(|pair| pair[0] > pair[1]) {
            return Err(Error::InvalidInput("bitmap IDs must be sorted"));
        }
        if INSERT && ids.last().is_some_and(|id| *id >= self.id_bound) {
            return Err(Error::Bounds);
        }
        self.nodes.validate(storage)?;
        let initialized_nodes = self.nodes.node_capacity();
        if INSERT {
            if let Some(id) = ids.last() {
                let node = *id / BITS_PER_NODE;
                if node >= initialized_nodes {
                    self.nodes.ensure_nodes(storage, node + 1)?;
                }
            }
        }
        let mut cursor = 0;
        let mut changed = 0;
        while cursor < ids.len() {
            let first = ids[cursor];
            let node = first / BITS_PER_NODE;
            if !INSERT && (first >= self.id_bound || node >= initialized_nodes) {
                break;
            }
            let remaining = BITS_PER_NODE - first % BITS_PER_NODE;
            let mut end = cursor + 1;
            while end < ids.len() && ids[end] - first < remaining && ids[end] < self.id_bound {
                end += 1;
            }
            let first_byte = first / 8;
            let span = (ids[end - 1] / 8 - first_byte + 1) as usize;
            let bytes = &mut workspace.bytes_mut()[..span];
            if node < initialized_nodes {
                // An earlier group may already have committed. A read failure
                // must not return a partially applied mutation to its caller.
                self.nodes
                    .read_at(storage, first_byte, bytes)
                    .expect("bitmap grouped mutation read");
            } else {
                bytes.fill(0);
            }
            let mut run_start = 0;
            let mut run_end = 0;
            while cursor < end {
                let byte = ids[cursor] / 8;
                let at = (byte - first_byte) as usize;
                let mut mask = 0;
                while cursor < end && ids[cursor] / 8 == byte {
                    mask |= 1u8 << (ids[cursor] % 8);
                    cursor += 1;
                }
                let before = bytes[at];
                let after = if INSERT {
                    before | mask
                } else {
                    before & !mask
                };
                if before != after {
                    if run_end != 0 && at != run_end {
                        self.nodes
                            .write_at(
                                storage,
                                first_byte + run_start as u64,
                                &bytes[run_start..run_end],
                            )
                            .expect("bitmap grouped mutation write");
                        run_end = 0;
                    }
                    if run_end == 0 {
                        run_start = at;
                    }
                    bytes[at] = after;
                    run_end = at + 1;
                    changed += u64::from((before ^ after).count_ones());
                }
            }
            if run_end != 0 {
                self.nodes
                    .write_at(
                        storage,
                        first_byte + run_start as u64,
                        &bytes[run_start..run_end],
                    )
                    .expect("bitmap grouped mutation write");
            }
        }
        // Distinct changed bits bound this update by id_bound; duplicates never
        // contribute twice, including within one encoded byte.
        if INSERT {
            self.count += changed;
        } else {
            self.count -= changed;
        }
        Ok(changed)
    }

    /// Check a nondecreasing batch, fetching each distinct node at most once.
    ///
    /// `out.len()` must equal `ids.len()`. Duplicates are allowed. Invalid
    /// ordering or output length rejects before changing `out` or reading
    /// stable bytes. Work is bounded by the supplied slice: at most one fetch
    /// per input ID, and no allocation or persistent cache is used. Each node
    /// fetch spans only the first through last needed byte (one for a
    /// singleton), never crossing the node's logical 4 KiB boundary.
    pub fn contains_grouped(
        &self,
        storage: &dyn Storage,
        ids: &[u64],
        out: &mut [bool],
        workspace: &mut Workspace,
    ) -> Result<()> {
        if ids.len() != out.len() {
            return Err(Error::InvalidInput("bitmap batch output length"));
        }
        if ids.windows(2).any(|pair| pair[0] > pair[1]) {
            return Err(Error::InvalidInput("bitmap batch IDs must be sorted"));
        }
        self.nodes.validate(storage)?;
        let mut at = 0;
        while at < ids.len() {
            let node = ids[at] / BITS_PER_NODE;
            if ids[at] >= self.id_bound || node >= self.nodes.node_capacity() {
                out[at..].fill(false);
                break;
            }
            let first = at;
            at += 1;
            while at < ids.len() && ids[at] < self.id_bound && ids[at] / BITS_PER_NODE == node {
                at += 1;
            }
            let first_byte = ids[first] / 8;
            let span = (ids[at - 1] / 8 - first_byte + 1) as usize;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.nodes.read_at(storage, first_byte, bytes)?;
            for index in first..at {
                let byte = (ids[index] / 8 - first_byte) as usize;
                out[index] = bytes[byte] & (1u8 << (ids[index] % 8)) != 0;
            }
        }
        Ok(())
    }

    /// Iterate present bits in ascending order within `start..end`.
    ///
    /// Both bounds must belong to `0..=id_bound`, and `start <= end`.
    /// Reads at most `max_nodes` nodes and emits at most `out.len()` IDs.
    /// Empty nodes still consume the node budget, so a sparse range cannot
    /// hide an unbounded scan behind a small output. A zero budget/output
    /// makes no progress. Never-allocated trailing IDs are known absent.
    /// Boundary fetches include only the selected 64-bit words; complete
    /// interior nodes still use one full-node read.
    pub fn range(
        &self,
        storage: &dyn Storage,
        start: u64,
        end: u64,
        out: &mut [u64],
        max_nodes: usize,
        workspace: &mut Workspace,
    ) -> Result<RangePage> {
        if start > end || end > self.id_bound {
            return Err(Error::Bounds);
        }
        self.nodes.validate(storage)?;
        let stored_end = self.nodes.node_capacity().saturating_mul(BITS_PER_NODE);
        let end = end.min(stored_end);
        let mut next = start;
        let mut result = RangePage {
            written: 0,
            nodes_read: 0,
            next: None,
        };
        while next < end && result.nodes_read < max_nodes && result.written < out.len() {
            let node = next / BITS_PER_NODE;
            let page_base = node * BITS_PER_NODE;
            let node_end = end.min(page_base.saturating_add(BITS_PER_NODE));
            let first_word = ((next - page_base) / 64) as usize;
            let end_word = ((node_end - page_base - 1) / 64 + 1) as usize;
            let span = (end_word - first_word) * 8;
            self.nodes.read_at(
                storage,
                page_base / 8 + (first_word * 8) as u64,
                &mut workspace.bytes_mut()[..span],
            )?;
            let bytes = &workspace.bytes()[..span];
            result.nodes_read += 1;
            let mut word_at = first_word;
            while word_at < end_word && next < node_end {
                let base = page_base + word_at as u64 * 64;
                let offset = (word_at - first_word) * 8;
                let mut word = u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap());
                word &= u64::MAX << (next - base);
                let valid_bits = (node_end - base).min(64);
                if valid_bits < 64 {
                    word &= (1u64 << valid_bits) - 1;
                }
                while word != 0 {
                    let id = base + u64::from(word.trailing_zeros());
                    out[result.written] = id;
                    result.written += 1;
                    next = id + 1;
                    if result.written == out.len() {
                        result.next = (next < end).then_some(next);
                        return Ok(result);
                    }
                    word &= word - 1;
                }
                next = base.saturating_add(64).min(node_end);
                word_at += 1;
            }
        }
        result.next = (next < end).then_some(next);
        Ok(result)
    }

    /// Release all stable blocks and the collection's live owner identity.
    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }
}

#[cfg(test)]
#[path = "bitmap_set_tests.rs"]
mod tests;
