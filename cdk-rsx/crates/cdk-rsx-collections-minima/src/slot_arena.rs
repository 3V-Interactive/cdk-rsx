//! Direct-indexed stable slots with owner-bound generational handles.

const SOURCE_POLICY: [u8; 32] =
    cdk_rsx_source_policy::source_policy!("slot_arena.rs", "indexed.rs");

use crate::{
    BLOCK_BYTES, Collection, CollectionId, Error, Fixed, NODE_BYTES, Result, Storage, Workspace,
    indexed::{logical_at, position},
};
use core::marker::PhantomData;

const NONE: u64 = u64::MAX;
const LIVE: u64 = u64::MAX - 1;
const RETIRED: u64 = u64::MAX - 2;
const HEADER_BYTES: usize = 16;

/// A nonowning arena address. Copying it never retains the arena or its value.
///
/// Identity includes the collection, slot index, and generation. A removed slot
/// never becomes valid for the same handle again, including at generation
/// saturation. Handles from another arena reject before reading stable payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct SlotId {
    collection: CollectionId,
    index: u64,
    generation: u64,
}

// SAFETY: the handle contains only nonowning scalar identity fields.
unsafe impl cdk_rsx_engine_nyxus::NyxusData for SlotId {
    const __NYXUS_POLICY: [u8; 32] = <Self as Fixed>::CONTRACT;
}

impl Fixed for SlotId {
    const WIDTH: usize = <(CollectionId, u64, u64) as Fixed>::WIDTH;
    const CONTRACT: [u8; 32] = crate::width_contract(
        "minima-slot-id-le-v1",
        Self::WIDTH,
        &[SOURCE_POLICY, crate::MINIMA_POLICY, CollectionId::CONTRACT],
    );

    fn encode(&self, out: &mut [u8]) {
        self.collection.encode(&mut out[..CollectionId::WIDTH]);
        self.index
            .encode(&mut out[CollectionId::WIDTH..CollectionId::WIDTH + 8]);
        self.generation.encode(&mut out[CollectionId::WIDTH + 8..]);
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        let (collection, index, generation) = <(CollectionId, u64, u64)>::decode(bytes)?;
        if generation == 0 {
            return Err(Error::Corrupt("Minima SlotId zero generation"));
        }
        Ok(Self {
            collection,
            index,
            generation,
        })
    }
}

// SAFETY: the owner identity, index, and generation use canonical fixed bytes;
// derived lexicographic Ord agrees with equality of those exact fields.
unsafe impl crate::FixedKey for SlotId {}

impl SlotId {
    /// Form a nonowning address from saved identity fields. This constructor
    /// rejects generation zero; the arena checks live owner, bounds, state and
    /// generation on every access. Construction never grants storage authority.
    pub fn new(collection: CollectionId, index: u64, generation: u64) -> Result<Self> {
        if generation == 0 {
            return Err(Error::InvalidInput("Minima SlotId zero generation"));
        }
        Ok(Self {
            collection,
            index,
            generation,
        })
    }

    pub fn index(self) -> u64 {
        self.index
    }

    pub fn generation(self) -> u64 {
        self.generation
    }

    pub fn collection(self) -> CollectionId {
        self.collection
    }
}

/// Fixed-width stable slots with constant-time allocation and removal.
///
/// Every slot has a 16-byte header: little-endian generation and a word that is
/// either live, retired, or the next free index. The fixed encoded value follows
/// it. Nodes pack `floor(4096 / (16 + T::WIDTH))` slots without straddling.
/// Free-list metadata belongs to the slot layout, never the value encoding.
///
/// Removed slots retain their next generation. Blocks stay allocated until
/// arena retirement, even when every value is removed; this preserves stale
/// address rejection without a second generation index. A slot removed at
/// generation `u64::MAX` retires permanently instead of wrapping. Ordinary Drop
/// retires whole blocks through the collection's rooted allocator authority.
///
/// ```
/// use cdk_rsx_collections_minima::{Arena, SlotArena, Workspace};
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut storage = Arena::format(VecMemory::new()).unwrap();
/// let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
/// let mut workspace = workspace_buffer.workspace();
/// let mut arena = SlotArena::<u64>::new(&mut storage).unwrap();
/// let old = arena.allocate(&mut storage, &7, &mut workspace).unwrap();
/// assert_eq!(arena.remove(&mut storage, old, &mut workspace).unwrap(), Some(7));
/// let current = arena.allocate(&mut storage, &9, &mut workspace).unwrap();
/// assert_eq!(old.index(), current.index());
/// assert_ne!(old.generation(), current.generation());
/// assert_eq!(arena.get(&storage, old, &mut workspace).unwrap(), None);
/// assert_eq!(arena.get(&storage, current, &mut workspace).unwrap(), Some(9));
/// ```
///
/// The slot header must fit beside the value; known invalid widths fail to build:
/// ```compile_fail
/// use cdk_rsx_collections_minima::{Arena, SlotArena};
/// use cdk_rsx_platform::memory::VecMemory;
/// let mut storage = Arena::format(VecMemory::new()).unwrap();
/// let _ = SlotArena::<[u8; 4096]>::new(&mut storage);
/// ```
#[repr(C)]
pub struct SlotArena<T: Fixed> {
    collection: Collection,
    slots: u64,
    len: u64,
    free: u64,
    value: PhantomData<T>,
}

// SAFETY: only the retained collection directory and scalar metadata are owned.
// Decoded T values and borrowed workspace are never retained in this descriptor.
unsafe impl<T: Fixed> cdk_rsx_engine_nyxus::NyxusData for SlotArena<T> {
    const __NYXUS_POLICY: [u8; 32] = Self::CONTRACT;
}

impl<T: Fixed> SlotArena<T> {
    /// Complete fixed-value and collection interpretation contract.
    pub const CONTRACT: [u8; 32] = crate::contract(
        "minima-slot-arena-v1",
        &[],
        &[crate::MINIMA_POLICY, SOURCE_POLICY, T::CONTRACT],
    );

    pub const SLOT_BYTES: usize = {
        assert!(
            T::WIDTH > 0,
            "Minima SlotArena values must have nonzero width"
        );
        assert!(
            T::WIDTH <= NODE_BYTES - HEADER_BYTES,
            "Minima SlotArena value exceeds a node"
        );
        HEADER_BYTES + T::WIDTH
    };
    pub const SLOTS_PER_NODE: u64 = (NODE_BYTES / Self::SLOT_BYTES) as u64;

    /// Construct an empty arena without claiming a stable payload block.
    pub fn new(storage: &mut dyn Storage) -> Result<Self> {
        let _ = Self::SLOTS_PER_NODE;
        Ok(Self {
            collection: Collection::new(storage)?,
            slots: 0,
            len: 0,
            free: NONE,
            value: PhantomData,
        })
    }

    /// Nonowning identity for saving or reconstructing checked slot addresses.
    pub fn identity(&self) -> CollectionId {
        self.collection.identity()
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Number of initialized slots, including free and permanently retired ones.
    pub fn high_water(&self) -> u64 {
        self.slots
    }

    pub fn block_count(&self) -> usize {
        self.collection.block_count()
    }

    pub fn allocated_bytes(&self) -> u64 {
        self.block_count() as u64 * BLOCK_BYTES
    }

    /// Reuse the free-list head or initialize one new slot.
    ///
    /// Reuse reads one 16-byte header and writes one complete slot. Initializing a
    /// new slot reads no payload; crossing block capacity also initializes a new
    /// exclusive 64 KiB block. No allocator scan or per-entry allocation occurs.
    pub fn allocate(
        &mut self,
        storage: &mut dyn Storage,
        value: &T,
        workspace: &mut Workspace,
    ) -> Result<SlotId> {
        let next_len = self.len.checked_add(1).ok_or(Error::Capacity)?;
        let fresh = self.free == NONE;
        let index = if !fresh {
            let index = self.free;
            if index >= self.slots {
                self.collection.validate(storage)?;
                return Err(Error::Corrupt("Minima SlotArena free head"));
            }
            index
        } else {
            if self.slots >= RETIRED {
                self.collection.validate(storage)?;
                return Err(Error::Capacity);
            }
            self.slots
        };
        let (node, at) = position(index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
        let address = logical_at(node, at)?;
        let (generation, next_free) = if !fresh {
            self.collection.read_at(
                storage,
                address,
                &mut workspace.bytes_mut()[..HEADER_BYTES],
            )?;
            let (generation, next) = self.header(&workspace.bytes()[..HEADER_BYTES])?;
            if next == LIVE || next == RETIRED {
                return Err(Error::Corrupt("Minima SlotArena free slot"));
            }
            (generation, next)
        } else {
            (1, NONE)
        };
        let nodes = node.checked_add(1).ok_or(Error::Capacity)?;
        let encoded = &mut workspace.bytes_mut()[..Self::SLOT_BYTES];
        encoded[..8].copy_from_slice(&generation.to_le_bytes());
        encoded[8..HEADER_BYTES].copy_from_slice(&LIVE.to_le_bytes());
        value.encode(&mut encoded[HEADER_BYTES..]);
        if fresh && node >= self.collection.node_capacity() {
            self.collection.ensure_nodes(storage, nodes)?;
        }
        self.collection
            .write_at(storage, address, &workspace.bytes()[..Self::SLOT_BYTES])?;
        self.len = next_len;
        if fresh {
            self.slots += 1;
        } else {
            self.free = next_free;
        }
        Ok(SlotId {
            collection: self.collection.identity(),
            index,
            generation,
        })
    }

    /// Allocate a slice with the same IDs and free-list order as scalar calls.
    ///
    /// All free headers, slot extents and counts are checked before persistent
    /// mutation. Fresh slots need no stable reads. The returned ID vector also
    /// stages the allocation plan; reuse adds one transient index permutation
    /// to reject free-list cycles and group adjacent complete slots per node.
    /// No unrelated slot or node tail is rewritten. Temporary space is bounded
    /// by the input length; provider mutation failures abort for IC rollback.
    pub fn allocate_from_slice(
        &mut self,
        storage: &mut dyn Storage,
        values: &[T],
        workspace: &mut Workspace,
    ) -> Result<Vec<SlotId>> {
        self.collection.validate(storage)?;
        let count = u64::try_from(values.len()).map_err(|_| Error::Capacity)?;
        let next_len = self.len.checked_add(count).ok_or(Error::Capacity)?;
        if values.is_empty() {
            return Ok(Vec::new());
        }
        let collection = self.identity();
        let mut ids = Vec::with_capacity(values.len());
        let mut free = self.free;
        while free != NONE && ids.len() < values.len() {
            if free >= self.slots {
                return Err(Error::Corrupt("Minima SlotArena free head"));
            }
            let (node, at) = position(free, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
            self.collection.read_at(
                storage,
                logical_at(node, at)?,
                &mut workspace.bytes_mut()[..HEADER_BYTES],
            )?;
            let (generation, next) = self.header(&workspace.bytes()[..HEADER_BYTES])?;
            if next == LIVE || next == RETIRED {
                return Err(Error::Corrupt("Minima SlotArena free slot"));
            }
            ids.push(SlotId {
                collection,
                index: free,
                generation,
            });
            free = next;
        }
        let reused = ids.len();
        let fresh = values.len() - reused;
        let next_slots = self
            .slots
            .checked_add(fresh as u64)
            .filter(|slots| *slots <= RETIRED)
            .ok_or(Error::Capacity)?;
        let mut required_nodes = self.collection.node_capacity();
        if fresh != 0 {
            let (node, at) = position(next_slots - 1, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
            logical_at(node, at)?
                .checked_add(Self::SLOT_BYTES as u64)
                .ok_or(Error::Capacity)?;
            required_nodes = node.checked_add(1).ok_or(Error::Capacity)?;
            for index in self.slots..next_slots {
                ids.push(SlotId {
                    collection,
                    index,
                    generation: 1,
                });
            }
        }
        // Existing free entries may be in arbitrary order. Sort indices, never
        // the output IDs or their association with the input values.
        let order = if reused != 0 {
            let mut order: Vec<_> = (0..ids.len()).collect();
            order.sort_unstable_by_key(|index| ids[*index].index);
            if order
                .windows(2)
                .any(|pair| ids[pair[0]].index == ids[pair[1]].index)
                || (free != NONE
                    && order
                        .binary_search_by_key(&free, |index| ids[*index].index)
                        .is_ok())
            {
                return Err(Error::Corrupt("Minima SlotArena free cycle"));
            }
            Some(order)
        } else {
            None
        };
        if required_nodes > self.collection.node_capacity() {
            self.collection
                .ensure_nodes(storage, required_nodes)
                .expect("Minima slot batch allocation");
        }
        let input_at = |cursor: usize| order.as_ref().map_or(cursor, |order| order[cursor]);
        let mut cursor = 0;
        while cursor < ids.len() {
            let first = ids[input_at(cursor)].index;
            let (node, at) = position(first, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
            let remaining = Self::SLOTS_PER_NODE - first % Self::SLOTS_PER_NODE;
            let mut end = cursor + 1;
            while end < ids.len()
                && end - cursor < remaining as usize
                && ids[input_at(end)].index == first + (end - cursor) as u64
            {
                end += 1;
            }
            let bytes = &mut workspace.bytes_mut()[..(end - cursor) * Self::SLOT_BYTES];
            for (input, encoded) in (cursor..end)
                .map(input_at)
                .zip(bytes.chunks_exact_mut(Self::SLOT_BYTES))
            {
                encoded[..8].copy_from_slice(&ids[input].generation.to_le_bytes());
                encoded[8..HEADER_BYTES].copy_from_slice(&LIVE.to_le_bytes());
                values[input].encode(&mut encoded[HEADER_BYTES..]);
            }
            self.collection
                .write_at(
                    storage,
                    logical_at(node, at).expect("preflighted Minima slot address"),
                    bytes,
                )
                .expect("Minima slot batch write");
            cursor = end;
        }
        self.len = next_len;
        self.slots = next_slots;
        self.free = free;
        Ok(ids)
    }

    /// Check collection, bounds, slot liveness and generation without decoding
    /// the value. A valid slot reads only its 16-byte header, with no workspace.
    pub fn contains(&self, storage: &dyn Storage, id: SlotId) -> Result<bool> {
        if !self.check_address(storage, id)? {
            return Ok(false);
        }
        let (node, at) = position(id.index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
        let mut bytes = [0; HEADER_BYTES];
        self.collection
            .read_at(storage, logical_at(node, at)?, &mut bytes)?;
        let (generation, state) = self.header(&bytes)?;
        Ok(state == LIVE && generation == id.generation)
    }

    /// Read a complete fixed slot once, checking collection, bounds, liveness,
    /// and generation before decoding its value. A stale same-arena address
    /// returns None. The header and value share one provider read.
    pub fn get(
        &self,
        storage: &dyn Storage,
        id: SlotId,
        workspace: &mut Workspace,
    ) -> Result<Option<T>> {
        if !self.check_address(storage, id)? {
            return Ok(None);
        }
        let (node, at) = position(id.index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
        self.collection.read_at(
            storage,
            logical_at(node, at)?,
            &mut workspace.bytes_mut()[..Self::SLOT_BYTES],
        )?;
        let bytes = &workspace.bytes()[..Self::SLOT_BYTES];
        let (generation, state) = self.header(&bytes[..HEADER_BYTES])?;
        if state != LIVE || generation != id.generation {
            return Ok(None);
        }
        T::decode(&bytes[HEADER_BYTES..]).map(Some)
    }

    /// Visit addresses in nondecreasing slot-index order, reading each node
    /// group once. Duplicates are allowed; each address independently checks
    /// its live state and generation, and stale/out-of-bounds addresses visit
    /// `None` just like `get`.
    ///
    /// Foreign owners and invalid ordering reject before payload reads or
    /// visitor calls. The caller controls result storage. Each fetch spans its
    /// first requested slot through its last, bounded by one node, with no
    /// allocation or retained cache. Return false to stop after that visit.
    pub fn get_many(
        &self,
        storage: &dyn Storage,
        ids: &[SlotId],
        mut visit: impl FnMut(SlotId, Option<T>) -> bool,
        workspace: &mut Workspace,
    ) -> Result<usize> {
        if ids
            .iter()
            .any(|id| id.collection != self.collection.identity())
        {
            self.collection.validate(storage)?;
            return Err(Error::InvalidInput("Minima SlotArena foreign owner"));
        }
        if ids.windows(2).any(|pair| pair[0].index > pair[1].index) {
            self.collection.validate(storage)?;
            return Err(Error::InvalidInput(
                "Minima SlotArena addresses must be sorted",
            ));
        }
        self.collection.validate(storage)?;
        let mut cursor = 0;
        while cursor < ids.len() {
            let first = ids[cursor];
            if first.index >= self.slots || first.generation == 0 {
                cursor += 1;
                if !visit(first, None) {
                    return Ok(cursor);
                }
                continue;
            }
            let (node, at) = position(first.index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
            let remaining = (Self::SLOTS_PER_NODE - first.index % Self::SLOTS_PER_NODE)
                .min(self.slots - first.index);
            let mut group_end = cursor + 1;
            // Owner/order preflight makes the subtraction nonnegative; the
            // smaller node/high-water extent excludes uninitialized slots.
            while group_end < ids.len() && ids[group_end].index - first.index < remaining {
                group_end += 1;
            }
            let span = (ids[group_end - 1].index - first.index + 1) as usize * Self::SLOT_BYTES;
            self.collection.read_at(
                storage,
                logical_at(node, at)?,
                &mut workspace.bytes_mut()[..span],
            )?;
            let bytes = &workspace.bytes()[..span];
            while cursor < group_end {
                let id = ids[cursor];
                let at = (id.index - first.index) as usize * Self::SLOT_BYTES;
                let slot = &bytes[at..at + Self::SLOT_BYTES];
                let value = if id.generation == 0 {
                    None
                } else {
                    let (generation, state) = self.header(&slot[..HEADER_BYTES])?;
                    if state == LIVE && generation == id.generation {
                        Some(T::decode(&slot[HEADER_BYTES..])?)
                    } else {
                        None
                    }
                };
                cursor += 1;
                if !visit(id, value) {
                    return Ok(cursor);
                }
            }
        }
        Ok(cursor)
    }

    /// Replace a live value. Returns false for a stale same-arena address.
    pub fn set(
        &mut self,
        storage: &mut dyn Storage,
        id: SlotId,
        value: &T,
        workspace: &mut Workspace,
    ) -> Result<bool> {
        if !self.check_address(storage, id)? {
            return Ok(false);
        }
        let (node, at) = position(id.index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
        self.collection.read_at(
            storage,
            logical_at(node, at)?,
            &mut workspace.bytes_mut()[..HEADER_BYTES],
        )?;
        let (generation, state) = self.header(&workspace.bytes()[..HEADER_BYTES])?;
        if state != LIVE || generation != id.generation {
            return Ok(false);
        }
        let address = logical_at(node, at + HEADER_BYTES)?;
        value.encode(&mut workspace.bytes_mut()[..T::WIDTH]);
        self.collection
            .write_at(storage, address, &workspace.bytes()[..T::WIDTH])?;
        Ok(true)
    }

    /// Remove a live value and link its incremented generation onto the free
    /// list. A saturated generation is permanently retired, never reused.
    pub fn remove(
        &mut self,
        storage: &mut dyn Storage,
        id: SlotId,
        workspace: &mut Workspace,
    ) -> Result<Option<T>> {
        if !self.check_address(storage, id)? {
            return Ok(None);
        }
        let (node, at) = position(id.index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
        self.collection.read_at(
            storage,
            logical_at(node, at)?,
            &mut workspace.bytes_mut()[..Self::SLOT_BYTES],
        )?;
        let bytes = &workspace.bytes()[..Self::SLOT_BYTES];
        let (generation, state) = self.header(&bytes[..HEADER_BYTES])?;
        if state != LIVE || generation != id.generation {
            return Ok(None);
        }
        let value = T::decode(&bytes[HEADER_BYTES..])?;
        let (next_generation, next) = if generation == u64::MAX {
            (generation, RETIRED)
        } else {
            (generation + 1, self.free)
        };
        let encoded = &mut workspace.bytes_mut()[..HEADER_BYTES];
        encoded[..8].copy_from_slice(&next_generation.to_le_bytes());
        encoded[8..].copy_from_slice(&next.to_le_bytes());
        self.collection.write_at(
            storage,
            logical_at(node, at)?,
            &workspace.bytes()[..HEADER_BYTES],
        )?;
        self.len -= 1;
        if next != RETIRED {
            self.free = id.index;
        }
        Ok(Some(value))
    }

    /// Remove a live slot without reading or decoding its value.
    ///
    /// Like `remove`, this checks the collection, provider root, bounds, live
    /// state and generation, then advances the generation and free list. It
    /// reads and writes only the 16-byte slot header and needs no workspace.
    /// The uninterpreted payload is discarded: unlike `remove`, this operation
    /// does not validate its encoded bits or construct a decoded `T`. Fixed
    /// payloads own no stable allocations. A stale same-arena address returns
    /// false; a saturated generation is permanently retired.
    pub fn remove_discard(&mut self, storage: &mut dyn Storage, id: SlotId) -> Result<bool> {
        if !self.check_address(storage, id)? {
            return Ok(false);
        }
        let (node, at) = position(id.index, Self::SLOTS_PER_NODE, Self::SLOT_BYTES);
        let address = logical_at(node, at)?;
        let mut bytes = [0; HEADER_BYTES];
        self.collection.read_at(storage, address, &mut bytes)?;
        let (generation, state) = self.header(&bytes)?;
        if state != LIVE || generation != id.generation {
            return Ok(false);
        }
        let (next_generation, next) = if generation == u64::MAX {
            (generation, RETIRED)
        } else {
            (generation + 1, self.free)
        };
        bytes[..8].copy_from_slice(&next_generation.to_le_bytes());
        bytes[8..].copy_from_slice(&next.to_le_bytes());
        self.collection.write_at(storage, address, &bytes)?;
        self.len -= 1;
        if next != RETIRED {
            self.free = id.index;
        }
        Ok(true)
    }

    pub fn retire(self, storage: &mut dyn Storage) -> Result<()> {
        self.collection.retire(storage)
    }

    fn check_address(&self, storage: &dyn Storage, id: SlotId) -> Result<bool> {
        if id.collection != self.collection.identity() {
            self.collection.validate(storage)?;
            return Err(Error::InvalidInput("Minima SlotArena foreign owner"));
        }
        if id.index >= self.slots || id.generation == 0 {
            self.collection.validate(storage)?;
            return Ok(false);
        }
        // Nonempty read_at validates the live owner and block generation before
        // lending any bytes. No extra retained authority borrow is needed here.
        Ok(true)
    }

    fn header(&self, bytes: &[u8]) -> Result<(u64, u64)> {
        let generation = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        let next = u64::from_le_bytes(bytes[8..HEADER_BYTES].try_into().unwrap());
        if generation == 0
            || (next != LIVE && next != RETIRED && next != NONE && next >= self.slots)
        {
            return Err(Error::Corrupt("Minima SlotArena slot header"));
        }
        Ok((generation, next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Arena;
    use cdk_rsx_platform::memory::VecMemory;

    #[test]
    fn presence_rejects_corrupt_slot_headers() {
        let mut storage = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = crate::NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
        let id = slots.allocate(&mut storage, &7, &mut workspace).unwrap();
        for (generation, state) in [(0u64, LIVE), (1, slots.slots)] {
            let mut bytes = [0; HEADER_BYTES];
            bytes[..8].copy_from_slice(&generation.to_le_bytes());
            bytes[8..].copy_from_slice(&state.to_le_bytes());
            slots.collection.write_at(&mut storage, 0, &bytes).unwrap();
            assert_eq!(
                slots.contains(&storage, id),
                Err(Error::Corrupt("Minima SlotArena slot header"))
            );
            let before = (slots.len, slots.slots, slots.free);
            assert_eq!(
                slots.remove_discard(&mut storage, id),
                Err(Error::Corrupt("Minima SlotArena slot header"))
            );
            assert_eq!((slots.len, slots.slots, slots.free), before);
        }
    }

    #[test]
    fn batch_free_cycle_rejects_before_mutating_slots_or_counters() {
        let mut storage = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = crate::NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
        let ids = slots
            .allocate_from_slice(&mut storage, &[1, 2], &mut w)
            .unwrap();
        for id in ids {
            slots.remove(&mut storage, id, &mut w).unwrap();
        }
        slots
            .collection
            .write_at(&mut storage, 8, &1u64.to_le_bytes())
            .unwrap();
        let before = (slots.len, slots.slots, slots.free);
        let mut bytes_before = [0; 48];
        slots
            .collection
            .read_at(&storage, 0, &mut bytes_before)
            .unwrap();
        for values in [&[3, 4][..], &[3, 4, 5][..]] {
            assert_eq!(
                slots.allocate_from_slice(&mut storage, values, &mut w),
                Err(Error::Corrupt("Minima SlotArena free cycle"))
            );
        }
        assert_eq!((slots.len, slots.slots, slots.free), before);
        let mut bytes_after = [0; 48];
        slots
            .collection
            .read_at(&storage, 0, &mut bytes_after)
            .unwrap();
        assert_eq!(bytes_after, bytes_before);
    }

    #[test]
    fn batch_arithmetic_rejects_before_payload_allocation() {
        let mut storage = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = crate::NodeBuffer::new();
        let mut w = buffer.workspace();
        let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
        for high_water in [RETIRED, u64::MAX / SlotArena::<u64>::SLOT_BYTES as u64] {
            slots.slots = high_water;
            assert_eq!(
                slots.allocate_from_slice(&mut storage, &[1], &mut w),
                Err(Error::Capacity)
            );
            assert_eq!(slots.slots, high_water);
            assert_eq!(slots.len, 0);
            assert_eq!(slots.block_count(), 0);
        }
        slots.slots = 0;
        slots.len = u64::MAX;
        assert_eq!(
            slots.allocate_from_slice(&mut storage, &[1], &mut w),
            Err(Error::Capacity)
        );
        assert_eq!(storage.root().allocated_blocks(), 0);
    }

    #[test]
    fn saturated_generation_retires_instead_of_wrapping() {
        let mut storage = Arena::format(VecMemory::new()).unwrap();
        let mut workspace_buffer = cdk_rsx_engine_minima::NodeBuffer::new();
        let mut workspace = workspace_buffer.workspace();
        let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
        let first = slots.allocate(&mut storage, &7, &mut workspace).unwrap();
        // Model an arena that has reached the final generation. The test writes
        // only through the owning collection and constructs its matching handle.
        slots
            .collection
            .write_at(&mut storage, 0, &u64::MAX.to_le_bytes())
            .unwrap();
        let last = SlotId {
            generation: u64::MAX,
            ..first
        };
        assert_eq!(
            slots.remove(&mut storage, last, &mut workspace).unwrap(),
            Some(7)
        );
        assert!(!slots.contains(&storage, last).unwrap());
        assert_eq!(slots.get(&storage, last, &mut workspace).unwrap(), None);
        let next = slots.allocate(&mut storage, &8, &mut workspace).unwrap();
        assert!(slots.contains(&storage, next).unwrap());
        assert_ne!(last.index(), next.index());
        assert_eq!(next.generation(), 1);
        assert_eq!(slots.high_water(), 2);
        assert_eq!(slots.len(), 1);
    }

    #[test]
    fn discard_retires_saturated_generations_without_reuse() {
        let mut storage = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = crate::NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut slots = SlotArena::<u64>::new(&mut storage).unwrap();
        let first = slots.allocate(&mut storage, &7, &mut workspace).unwrap();
        slots
            .collection
            .write_at(&mut storage, 0, &u64::MAX.to_le_bytes())
            .unwrap();
        let last = SlotId {
            generation: u64::MAX,
            ..first
        };
        assert!(slots.remove_discard(&mut storage, last).unwrap());
        assert!(!slots.remove_discard(&mut storage, last).unwrap());
        assert_eq!(slots.len(), 0);
        let next = slots.allocate(&mut storage, &8, &mut workspace).unwrap();
        assert_eq!((next.index(), next.generation()), (1, 1));
        assert_eq!(slots.get(&storage, last, &mut workspace).unwrap(), None);
        assert_eq!(slots.get(&storage, next, &mut workspace).unwrap(), Some(8));
    }

    #[test]
    fn discard_does_not_decode_payload_but_ordinary_remove_still_validates_it() {
        let mut storage = Arena::format(VecMemory::new()).unwrap();
        let mut buffer = crate::NodeBuffer::new();
        let mut workspace = buffer.workspace();
        let mut slots = SlotArena::<bool>::new(&mut storage).unwrap();
        let id = slots.allocate(&mut storage, &true, &mut workspace).unwrap();
        slots
            .collection
            .write_at(&mut storage, HEADER_BYTES as u64, &[2])
            .unwrap();
        let before = (slots.len, slots.slots, slots.free);
        assert_eq!(
            slots.remove(&mut storage, id, &mut workspace),
            Err(Error::Corrupt("fixed bool"))
        );
        assert_eq!((slots.len, slots.slots, slots.free), before);
        assert!(slots.remove_discard(&mut storage, id).unwrap());
        assert_eq!(slots.len(), 0);
        let next = slots
            .allocate(&mut storage, &false, &mut workspace)
            .unwrap();
        assert_eq!((next.index(), next.generation()), (id.index(), 2));
        assert_eq!(
            slots.get(&storage, next, &mut workspace).unwrap(),
            Some(false)
        );
    }
}
