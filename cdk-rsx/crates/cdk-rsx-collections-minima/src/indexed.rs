//! Fixed-width values indexed directly into aligned nodes.

const SOURCE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("indexed.rs");

use crate::{BLOCK_BYTES, Collection, Error, Fixed, NODE_BYTES, Result, Storage, Workspace};
use core::{marker::PhantomData, ops::Range};

/// A packed stable vector whose descriptor belongs in its owner's retained Data.
///
/// Each aligned 4 KiB node stores `floor(4096 / T::WIDTH)` values. Values never
/// straddle nodes. The retained length supplies occupancy; stable nodes contain
/// no record lengths, tags, or header. Whole unused trailing 64 KiB blocks are
/// returned after pop. Ordinary Drop retires the collection through its rooted
/// allocator authority.
///
/// Operations borrow the caller's reusable workspace, which can serve other
/// collections sequentially. No borrowed stable value escapes an operation.
/// `T::CONTRACT` and this collection's implementation belong in root admission.
///
/// ```
/// use cdk_rsx_collections_minima::{Arena, FixedVec, Workspace};
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut arena = Arena::format(VecMemory::new()).unwrap();
/// let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
/// let mut workspace = workspace_buffer.workspace();
/// let mut values = FixedVec::<u64>::new(&mut arena).unwrap();
/// values.push(&mut arena, &71, &mut workspace).unwrap();
/// assert_eq!(values.get(&arena, 0, &mut workspace).unwrap(), Some(71));
/// assert_eq!(values.pop(&mut arena, &mut workspace).unwrap(), Some(71));
/// assert_eq!(values.block_count(), 0);
/// ```
///
/// Zero-width records reject during compilation, rather than an operation:
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, FixedVec};
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut storage = Arena::format(VecMemory::new()).unwrap();
/// let _ = FixedVec::<()>::new(&mut storage);
/// ```
#[repr(C)]
pub struct FixedVec<T: Fixed> {
    collection: Collection,
    len: u64,
    value: PhantomData<T>,
}

// SAFETY: only the retained Collection directory and scalar length are owned.
// PhantomData describes the encoded contract; no decoded T is retained here.
unsafe impl<T: Fixed> cdk_rsx_engine_nyxus::NyxusData for FixedVec<T> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<T: Fixed> FixedVec<T> {
    /// Complete fixed-value and collection interpretation contract.
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-fixed-vec-v1",
        &[],
        &[crate::MINIMA_POLICY, SOURCE_POLICY, T::CONTRACT],
    );

    /// Source-known layout checks execute when a concrete collection is used.
    pub const VALUES_PER_NODE: u64 = {
        assert!(
            T::WIDTH > 0,
            "Minima FixedVec values must have nonzero width"
        );
        assert!(
            T::WIDTH <= NODE_BYTES,
            "Minima FixedVec value exceeds a node"
        );
        (NODE_BYTES / T::WIDTH) as u64
    };

    /// Construct an empty owner without claiming a stable payload block.
    pub fn new(storage: &mut dyn Storage) -> Result<Self> {
        let _ = Self::VALUES_PER_NODE;
        Ok(Self {
            collection: Collection::new(storage)?,
            len: 0,
            value: PhantomData,
        })
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }

    /// Stable payload capacity, including node tails and unused block nodes.
    pub fn allocated_bytes(&self) -> u64 {
        self.block_count() as u64 * BLOCK_BYTES
    }

    /// Read one exact-width value in one provider call. An out-of-bounds index
    /// reads no payload. Use get_many for repeated indices on the same node;
    /// successive scalar reads may lose execution-local first-read eligibility.
    pub fn get(
        &self,
        storage: &dyn Storage,
        index: u64,
        workspace: &mut Workspace,
    ) -> Result<Option<T>> {
        if index >= self.len {
            self.collection.validate(storage)?;
            return Ok(None);
        }
        let (node, at) = position(index, Self::VALUES_PER_NODE, T::WIDTH);
        self.collection.read_at(
            storage,
            logical_at(node, at)?,
            &mut workspace.bytes_mut()[..T::WIDTH],
        )?;
        T::decode(&workspace.bytes()[..T::WIDTH]).map(Some)
    }

    /// Replace one value with an exact-width write, without fetching its node.
    pub fn set(
        &mut self,
        storage: &mut dyn Storage,
        index: u64,
        value: &T,
        workspace: &mut Workspace,
    ) -> Result<()> {
        if index >= self.len {
            self.collection.validate(storage)?;
            return Err(Error::Bounds);
        }
        let (node, at) = position(index, Self::VALUES_PER_NODE, T::WIDTH);
        value.encode(&mut workspace.bytes_mut()[..T::WIDTH]);
        self.collection.write_at(
            storage,
            logical_at(node, at)?,
            &workspace.bytes()[..T::WIDTH],
        )
    }

    /// Append and return the new index. Allocation initializes complete blocks;
    /// ordinary appends write only one encoded value and read no stable bytes.
    pub fn push(
        &mut self,
        storage: &mut dyn Storage,
        value: &T,
        workspace: &mut Workspace,
    ) -> Result<u64> {
        let index = self.len;
        let next_len = index.checked_add(1).ok_or(Error::Capacity)?;
        let (node, at) = position(index, Self::VALUES_PER_NODE, T::WIDTH);
        let address = logical_at(node, at)?;
        let nodes = node.checked_add(1).ok_or(Error::Capacity)?;
        value.encode(&mut workspace.bytes_mut()[..T::WIDTH]);
        if node >= self.collection.node_capacity() {
            self.collection.ensure_nodes(storage, nodes)?;
        }
        self.collection
            .write_at(storage, address, &workspace.bytes()[..T::WIDTH])?;
        self.len = next_len;
        Ok(index)
    }

    /// Append a slice and return its half-open range of newly assigned indices.
    ///
    /// Performs the same logical appends as repeated `push`, with one encoded
    /// write per occupied node span and no stable reads. Capacity arithmetic is
    /// checked before allocating. An empty slice still validates the owner.
    pub fn extend_from_slice(
        &mut self,
        storage: &mut dyn Storage,
        values: &[T],
        workspace: &mut Workspace,
    ) -> Result<Range<u64>> {
        let start = self.len;
        let count = u64::try_from(values.len()).map_err(|_| Error::Capacity)?;
        let end = start.checked_add(count).ok_or(Error::Capacity)?;
        if values.is_empty() {
            self.collection.validate(storage)?;
            return Ok(start..end);
        }
        let (last_node, last_at) = position(end - 1, Self::VALUES_PER_NODE, T::WIDTH);
        logical_at(last_node, last_at)?
            .checked_add(T::WIDTH as u64)
            .ok_or(Error::Capacity)?;
        if last_node >= self.collection.node_capacity() {
            self.collection
                .ensure_nodes(storage, last_node.checked_add(1).ok_or(Error::Capacity)?)?;
        }
        self.write_slice(storage, start, values, workspace)?;
        self.len = end;
        Ok(start..end)
    }

    /// Replace a contiguous slice without reading existing values.
    ///
    /// Bounds reject before any write. Each occupied node span is encoded and
    /// written once, without clearing or writing node tails. Empty replacement
    /// at any position through len is valid and still checks the owner.
    pub fn set_slice(
        &mut self,
        storage: &mut dyn Storage,
        start: u64,
        values: &[T],
        workspace: &mut Workspace,
    ) -> Result<()> {
        let end = start
            .checked_add(u64::try_from(values.len()).map_err(|_| Error::Bounds)?)
            .ok_or(Error::Bounds)?;
        if end > self.len {
            self.collection.validate(storage)?;
            return Err(Error::Bounds);
        }
        if values.is_empty() {
            return self.collection.validate(storage);
        }
        self.write_slice(storage, start, values, workspace)
    }

    fn write_slice(
        &self,
        storage: &mut dyn Storage,
        mut index: u64,
        mut values: &[T],
        workspace: &mut Workspace,
    ) -> Result<()> {
        while !values.is_empty() {
            let (node, at) = position(index, Self::VALUES_PER_NODE, T::WIDTH);
            let take = values
                .len()
                .min((Self::VALUES_PER_NODE - index % Self::VALUES_PER_NODE) as usize);
            let bytes = &mut workspace.bytes_mut()[..take * T::WIDTH];
            for (value, encoded) in values[..take].iter().zip(bytes.chunks_exact_mut(T::WIDTH)) {
                value.encode(encoded);
            }
            self.collection
                .write_at(storage, logical_at(node, at)?, bytes)?;
            index += take as u64;
            values = &values[take..];
        }
        Ok(())
    }

    /// Remove the last value, returning wholly unused trailing stable blocks.
    pub fn pop(
        &mut self,
        storage: &mut dyn Storage,
        workspace: &mut Workspace,
    ) -> Result<Option<T>> {
        let Some(index) = self.len.checked_sub(1) else {
            self.collection.validate(storage)?;
            return Ok(None);
        };
        let (node, at) = position(index, Self::VALUES_PER_NODE, T::WIDTH);
        self.collection.read_at(
            storage,
            logical_at(node, at)?,
            &mut workspace.bytes_mut()[..T::WIDTH],
        )?;
        let value = T::decode(&workspace.bytes()[..T::WIDTH])?;
        let nodes = if index == 0 {
            0
        } else {
            (index - 1) / Self::VALUES_PER_NODE + 1
        };
        // The payload read checked the exact provider Root. Most pops keep
        // their complete physical block; only its final value needs retirement.
        if nodes.div_ceil(crate::NODES_PER_BLOCK) < self.collection.block_count() as u64 {
            self.collection.truncate_nodes(storage, nodes)?;
        }
        self.len = index;
        Ok(Some(value))
    }

    /// Visit a bounded half-open range in index order, fetching each node once.
    /// Boundary nodes read only the selected contiguous values; complete nodes
    /// use a full aligned node read. Return false from `visit` to stop. The
    /// return value counts visited values.
    pub fn scan(
        &self,
        storage: &dyn Storage,
        range: Range<u64>,
        mut visit: impl FnMut(u64, T) -> bool,
        workspace: &mut Workspace,
    ) -> Result<u64> {
        if range.start >= range.end || range.end > self.len {
            self.collection.validate(storage)?;
            return if range.start > range.end || range.end > self.len {
                Err(Error::Bounds)
            } else {
                Ok(0)
            };
        }
        let mut index = range.start;
        while index < range.end {
            let (node, at) = position(index, Self::VALUES_PER_NODE, T::WIDTH);
            let take =
                (Self::VALUES_PER_NODE - index % Self::VALUES_PER_NODE).min(range.end - index);
            let end = index + take;
            let bytes = if take == Self::VALUES_PER_NODE {
                &self.collection.read_node(storage, node, workspace)?[..]
            } else {
                let span = take as usize * T::WIDTH;
                self.collection.read_at(
                    storage,
                    logical_at(node, at)?,
                    &mut workspace.bytes_mut()[..span],
                )?;
                &workspace.bytes()[..span]
            };
            let mut at = 0;
            while index < end {
                let value = T::decode(&bytes[at..at + T::WIDTH])?;
                if !visit(index, value) {
                    return Ok(index - range.start + 1);
                }
                index += 1;
                at += T::WIDTH;
            }
        }
        Ok(index - range.start)
    }

    /// Visit sorted, nondecreasing indices, fetching each distinct node once.
    ///
    /// Each node group reads one contiguous span from its first requested value
    /// through its last. Singletons and repeated copies of one index read only
    /// one encoded value. Duplicate indices are visited separately. The caller
    /// retains control over request and result storage; this method allocates
    /// neither a permutation nor a result vector. Unsorted or out-of-bounds input
    /// rejects before reading payload. Return false from `visit` to stop.
    pub fn get_many(
        &self,
        storage: &dyn Storage,
        indices: &[u64],
        mut visit: impl FnMut(u64, T) -> bool,
        workspace: &mut Workspace,
    ) -> Result<usize> {
        if indices.windows(2).any(|pair| pair[0] > pair[1]) {
            self.collection.validate(storage)?;
            return Err(Error::InvalidInput(
                "Minima FixedVec indices must be sorted",
            ));
        }
        if indices.last().is_some_and(|index| *index >= self.len) {
            self.collection.validate(storage)?;
            return Err(Error::Bounds);
        }
        if indices.is_empty() {
            self.collection.validate(storage)?;
            return Ok(0);
        }
        let mut cursor = 0;
        while cursor < indices.len() {
            let first = indices[cursor];
            let (node, at) = position(first, Self::VALUES_PER_NODE, T::WIDTH);
            let remaining = Self::VALUES_PER_NODE - first % Self::VALUES_PER_NODE;
            let mut group_end = cursor + 1;
            // Preflight proved nondecreasing input. Differences cannot underflow
            // and avoid recomputing a node division for every requested value.
            while group_end < indices.len() && indices[group_end] - first < remaining {
                group_end += 1;
            }
            // Both endpoints are in this fixed node, so this source-known
            // geometry bounds the span by NODE_BYTES without extra workspace.
            let span = (indices[group_end - 1] - first + 1) as usize * T::WIDTH;
            self.collection.read_at(
                storage,
                logical_at(node, at)?,
                &mut workspace.bytes_mut()[..span],
            )?;
            let bytes = &workspace.bytes()[..span];
            while cursor < group_end {
                let index = indices[cursor];
                let at = (index - first) as usize * T::WIDTH;
                let value = T::decode(&bytes[at..at + T::WIDTH])?;
                cursor += 1;
                if !visit(index, value) {
                    return Ok(cursor);
                }
            }
        }
        Ok(cursor)
    }

    /// Retire explicitly when a mutable storage capability is already available.
    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }
}

pub(crate) fn position(index: u64, per_node: u64, stride: usize) -> (u64, usize) {
    (index / per_node, (index % per_node) as usize * stride)
}

pub(crate) fn logical_at(node: u64, at: usize) -> Result<u64> {
    node.checked_mul(NODE_BYTES as u64)
        .and_then(|base| base.checked_add(at as u64))
        .ok_or(Error::Capacity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Arena;
    use cdk_rsx_platform::memory::VecMemory;

    #[test]
    fn slice_append_checks_last_value_extent_before_allocating() {
        let mut arena = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = crate::NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut values = FixedVec::<u64>::new(&mut arena).unwrap();
        // Exercise arithmetic independently of physical address-space limits.
        // No owning capability is constructed or altered by this test setup.
        values.len = u64::MAX / 8;
        assert_eq!(
            values.extend_from_slice(&mut arena, &[1], &mut workspace),
            Err(Error::Capacity)
        );
        assert_eq!(values.block_count(), 0);
        assert_eq!(arena.root().allocated_blocks(), 0);
    }
}
