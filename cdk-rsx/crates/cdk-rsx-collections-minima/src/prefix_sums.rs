//! Immutable exact `u64` range sums using two prefix endpoints.
//!
//! Each entry is the little-endian 8-byte sum through that input position.
//! There are 512 entries per aligned 4 KiB node, no per-entry lengths and no
//! node headers. The retained descriptor holds the input length and total.
//! Construction rejects arithmetic overflow before allocating collection
//! storage. Queries use ordinary exact subtraction; sums never wrap.
//!
//! This representation is useful for many range-sum queries over an immutable
//! nonnegative sequence: a range fetches at most two nodes regardless of its
//! width. It does not retain the original values or support point updates.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("prefix_sums.rs");

use crate::{Collection, Error, NODE_BYTES, Result, Storage, Workspace};
use cdk_rsx_engine_nyxus::NyxusData;

const ENTRIES_PER_NODE: u64 = NODE_BYTES as u64 / 8;
const _: () = assert!(NODE_BYTES.is_multiple_of(8));

/// Fixed layout and interpretation input for an owning memory contract.
pub const PREFIX_SUMS_POLICY: [u8; 32] = crate::contract(
    "MinimaFrozenPrefixSumsU64/v1",
    &[],
    &[SOURCE_POLICY, crate::MINIMA_POLICY],
);

/// A move-only frozen exact prefix index over an input sequence of `u64`s.
#[repr(C)]
pub struct FrozenPrefixSums {
    nodes: Collection,
    len: u64,
    total: u64,
}

// SAFETY: Collection owns its admitted retained directory/authority; len and
// total are inline integers. No decoded element or transient buffer survives.
// PREFIX_SUMS_POLICY pins the fixed encoding and arithmetic interpretation.
unsafe impl NyxusData for FrozenPrefixSums {
    const __NYXUS_POLICY: [u8; 32] = PREFIX_SUMS_POLICY;
}

impl FrozenPrefixSums {
    /// Build from an immutable input. Overflow rejects before any allocation.
    /// Stable space is eight bytes per input, rounded to exclusive 64 KiB
    /// blocks. The caller lends one reusable node workspace for the whole build.
    pub fn from_slice(
        storage: &mut dyn Storage,
        values: &[u64],
        workspace: &mut Workspace,
    ) -> Result<Self> {
        let first_len = values.len().min(ENTRIES_PER_NODE as usize);
        let mut first_total = 0u64;
        // The first node fits the existing workspace: compute its checked
        // prefixes during preflight instead of adding the same inputs twice.
        for (value, encoded) in values[..first_len]
            .iter()
            .zip(workspace.bytes_mut()[..first_len * 8].chunks_exact_mut(8))
        {
            first_total = first_total.checked_add(*value).ok_or(Error::Overflow)?;
            encoded.copy_from_slice(&first_total.to_le_bytes());
        }
        let total = values[first_len..]
            .iter()
            .try_fold(first_total, |sum, value| {
                sum.checked_add(*value).ok_or(Error::Overflow)
            })?;
        let len = u64::try_from(values.len()).map_err(|_| Error::Capacity)?;
        let mut nodes = Collection::new(storage)?;
        nodes.ensure_nodes(storage, len.div_ceil(ENTRIES_PER_NODE))?;
        if first_len != 0 {
            nodes.write_at(storage, 0, &workspace.bytes()[..first_len * 8])?;
        }
        let mut sum = first_total;
        for (node, chunk) in values[first_len..]
            .chunks(ENTRIES_PER_NODE as usize)
            .enumerate()
        {
            let bytes = &mut workspace.bytes_mut()[..chunk.len() * 8];
            for (at, value) in chunk.iter().enumerate() {
                // The preflight fold proved every nonnegative prefix fits.
                sum += *value;
                bytes[at * 8..at * 8 + 8].copy_from_slice(&sum.to_le_bytes());
            }
            nodes.write_at(storage, (node as u64 + 1) * NODE_BYTES as u64, bytes)?;
        }
        Ok(Self { nodes, len, total })
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Exact full-sequence total from the retained descriptor, with no fetch.
    pub fn total(&self) -> u64 {
        self.total
    }

    pub fn block_count(&self) -> usize {
        self.nodes.block_count()
    }

    /// Sum the first `end` inputs, with `0 <= end <= len`.
    /// Endpoints 0 and len need no fetch; others need one eight-byte fetch.
    pub fn prefix(
        &self,
        storage: &dyn Storage,
        end: u64,
        workspace: &mut Workspace,
    ) -> Result<u64> {
        if end > self.len {
            return Err(Error::Bounds);
        }
        if end == 0 {
            self.nodes.validate(storage)?;
            return Ok(0);
        }
        if end == self.len {
            self.nodes.validate(storage)?;
            return Ok(self.total);
        }
        self.read_prefix(storage, end, workspace)
    }

    /// Read sorted, nondecreasing prefix endpoints into caller-owned output.
    ///
    /// `out.len()` must equal `ends.len()`. Endpoints 0 and len use retained
    /// totals; each other node group uses one bounding fetch. Duplicates are
    /// allowed, no result container is allocated, and invalid length, ordering
    /// or bounds reject before changing output or reading payload.
    pub fn prefix_many(
        &self,
        storage: &dyn Storage,
        ends: &[u64],
        out: &mut [u64],
        workspace: &mut Workspace,
    ) -> Result<()> {
        if ends.len() != out.len() {
            return Err(Error::InvalidInput("prefix batch output length"));
        }
        if ends.windows(2).any(|pair| pair[0] > pair[1]) {
            return Err(Error::InvalidInput("prefix endpoints must be sorted"));
        }
        if ends.last().is_some_and(|end| *end > self.len) {
            return Err(Error::Bounds);
        }
        self.nodes.validate(storage)?;
        let mut cursor = 0;
        while cursor < ends.len() {
            let first = ends[cursor];
            if first == 0 {
                out[cursor] = 0;
                cursor += 1;
                continue;
            }
            if first == self.len {
                out[cursor..].fill(self.total);
                break;
            }
            let node = (first - 1) / ENTRIES_PER_NODE;
            let mut group_end = cursor + 1;
            while group_end < ends.len()
                && ends[group_end] < self.len
                && (ends[group_end] - 1) / ENTRIES_PER_NODE == node
            {
                group_end += 1;
            }
            let span = ((ends[group_end - 1] - first + 1) * 8) as usize;
            self.nodes
                .read_at(storage, (first - 1) * 8, &mut workspace.bytes_mut()[..span])?;
            let bytes = &workspace.bytes()[..span];
            for index in cursor..group_end {
                let at = ((ends[index] - first) * 8) as usize;
                out[index] = u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
            }
            cursor = group_end;
        }
        Ok(())
    }

    /// Sum the half-open input range `start..end` exactly.
    ///
    /// Rejects `start > end` or `end > len`. An empty or full sequence range
    /// needs no stable fetch. Other ranges need at most two eight-byte reads,
    /// sharing a single bounded span when both endpoints occupy one node. Work does
    /// not depend on the range's width, and no persistent cache is retained.
    pub fn sum(
        &self,
        storage: &dyn Storage,
        start: u64,
        end: u64,
        workspace: &mut Workspace,
    ) -> Result<u64> {
        if start > end || end > self.len {
            return Err(Error::Bounds);
        }
        if start == end {
            self.nodes.validate(storage)?;
            return Ok(0);
        }
        if start == 0 {
            return if end == self.len {
                self.nodes.validate(storage)?;
                Ok(self.total)
            } else {
                self.read_prefix(storage, end, workspace)
            };
        }
        if end == self.len {
            return Ok(self.total - self.read_prefix(storage, start, workspace)?);
        }
        let start_at = start - 1;
        let end_at = end - 1;
        let start_node = start_at / ENTRIES_PER_NODE;
        let end_node = end_at / ENTRIES_PER_NODE;
        if start_node == end_node {
            let span = ((end_at - start_at + 1) * 8) as usize;
            let bytes = &mut workspace.bytes_mut()[..span];
            self.nodes.read_at(storage, start_at * 8, bytes)?;
            let before = u64::from_le_bytes(bytes[..8].try_into().unwrap());
            let through = u64::from_le_bytes(bytes[span - 8..].try_into().unwrap());
            return Ok(through - before);
        }
        let before = self.read_prefix(storage, start, workspace)?;
        let through = self.read_prefix(storage, end, workspace)?;
        Ok(through - before)
    }

    fn read_prefix(
        &self,
        storage: &dyn Storage,
        end: u64,
        workspace: &mut Workspace,
    ) -> Result<u64> {
        let at = end - 1;
        let bytes = &mut workspace.bytes_mut()[..8];
        self.nodes.read_at(storage, at * 8, bytes)?;
        Ok(u64::from_le_bytes(bytes.try_into().unwrap()))
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.nodes.retire(storage)
    }
}

#[cfg(test)]
#[path = "prefix_sums_tests.rs"]
mod tests;
