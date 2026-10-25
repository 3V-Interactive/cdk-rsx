//! Resource-owned fixed slots for trusted collection structure. Public block
//! identities describe the backing controls/slabs only; a slot is an internal
//! payload address and has no independently retained or generational identity.
use super::*;

pub(super) const POOL_CONTROL: u64 = 2;
pub(super) const POOL_SLAB: u64 = 3;
pub(super) const H_PRIVATE_SLOTS: u64 = 208;
pub(super) const H_PRIVATE_BYTES: u64 = 216;
const _: () = assert!(H_PRIVATE_BYTES == H_PRIVATE_SLOTS + 8);
pub(super) const H_POOL_RESERVED: u64 = 224;
const CONTROL_MAGIC: u64 = 0x504f4f4c43545232;
const SLAB_MAGIC: u64 = 0x504f4f4c534c4231;
const CONTROL_BYTES: u64 = 104;
const _: () = assert!(BLOCK_HEADER + 16 <= MIN_BLOCK);
const SLAB_BYTES: u64 = 4096;
const SLAB_META: u64 = 64;
const C_AVAILABLE: u64 = 32;
const C_EMPTY: u64 = 40;
// The current allocation slab is deliberately not on the reusable list. Freeing
// an old full slab must not dirty the distant, partially filled allocation tail.
const C_ACTIVE: u64 = 48;
const C_HINTED: u64 = 56;
const POOL_ORDER: u64 = 4;
const POOL_RETURN_ORDER: u64 = 8;
// Private domains reuse only the buddy head-address arithmetic, not public
// AllocationGroup admission or accounting. Keeping these offsets identical lets
// existing split/coalesce/free-list helpers preserve domain isolation unchanged.
const C_HEADS: u64 = placement::G_HEADS + POOL_ORDER * 8;
const _: () = {
    assert!(SLAB_BYTES == MIN_BLOCK << POOL_ORDER);
    assert!(C_HINTED + 8 <= C_HEADS);
    assert!(CONTROL_BYTES == placement::G_HEADS + POOL_RETURN_ORDER * 8);
};
/// Bounded demand-refill preference for collection-private pools. These values
/// affect only a future refill, never the meaning or capacity of a saved slot.
/// Each slab remains 4 KiB; larger batches keep spare buddy fragments private to
/// this resource and size class until consumed or reclaimed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivatePoolRefill {
    Slab,
    FourSlabs,
    SixteenSlabs,
}
impl PrivatePoolRefill {
    const fn order(self) -> u64 {
        match self {
            Self::Slab => 4,
            Self::FourSlabs => 6,
            Self::SixteenSlabs => 8,
        }
    }
}
const S_FREE: u64 = 24;
const S_PREV: u64 = 48;
const S_NEXT: u64 = 56;
/// Alignment of payload addresses returned by [`StoreWrite::alloc_private`].
/// This is an address-layout guarantee, not independent access authority.
pub const PRIVATE_SLOT_ALIGNMENT: u64 = 8;
const _: () = {
    assert!(PRIVATE_SLOT_ALIGNMENT.is_power_of_two());
    assert!(ALLOCATION_ALIGNMENT.is_multiple_of(PRIVATE_SLOT_ALIGNMENT));
    assert!(BLOCK_HEADER.is_multiple_of(PRIVATE_SLOT_ALIGNMENT));
    assert!(SLAB_META.is_multiple_of(PRIVATE_SLOT_ALIGNMENT));
    assert!(64u64.is_multiple_of(PRIVATE_SLOT_ALIGNMENT));
};
/// Largest fixed structural slot supported by the shared private pool.
pub const MAX_PRIVATE_SLOT: u64 = SLAB_BYTES - BLOCK_HEADER - SLAB_META;

fn stride(len: u64) -> Result<u64> {
    let stride = len
        .checked_add(PRIVATE_SLOT_ALIGNMENT - 1)
        .ok_or(Error::Capacity)?
        & !(PRIVATE_SLOT_ALIGNMENT - 1);
    let stride = stride.max(64);
    if stride > MAX_PRIVATE_SLOT {
        return Err(Error::Capacity);
    }
    Ok(stride)
}
fn mask(capacity: u64) -> u64 {
    (1u64 << capacity) - 1
}

#[derive(Clone, Copy)]
struct Slab {
    control: BlockId,
    free: u64,
    capacity: u64,
    stride: u64,
    prev: u64,
    next: u64,
}
impl Slab {
    fn decode(bytes: &[u8]) -> Result<Self> {
        if get64(bytes, 0) != SLAB_MAGIC {
            return Err(Error::Corrupt("private slab magic"));
        }
        let slab = Self {
            control: id_at(bytes, 8).ok_or(Error::Corrupt("private slab control"))?,
            free: get64(bytes, 24),
            capacity: get64(bytes, 32),
            stride: get64(bytes, 40),
            prev: get64(bytes, 48),
            next: get64(bytes, 56),
        };
        if stride(slab.stride)? != slab.stride
            || slab.capacity != MAX_PRIVATE_SLOT / slab.stride
            || slab.capacity == 0
            || slab.capacity >= 64
            || slab.free & !mask(slab.capacity) != 0
        {
            return Err(Error::Corrupt("private slab geometry"));
        }
        Ok(slab)
    }
    fn live(self) -> u64 {
        self.capacity - u64::from(self.free.count_ones())
    }
}

impl<M: Memory> Write<'_, M> {
    fn promote_pool(&mut self, resource: ResourceId, block: BlockId, flags: u64) -> Result<()> {
        self.write(block.offset + B_FLAGS, &[flags as u8])?;
        self.block_reads.get_mut().remove(&(resource, block));
        self.object_reads.get_mut().remove(&resource);
        Ok(())
    }
    fn pool_control(&mut self, resource: ResourceId, slot_stride: u64) -> Result<BlockId> {
        // Admission precedes even cache hits: retirement/reuse never extends the
        // lifetime of a private pool. The cache stores identities, never bytes.
        let mut current = self.descriptor_field(resource, false, |d| d.pools)?;
        if let Some(block) = self.private_pools.get(&(resource, slot_stride)) {
            return Ok(*block);
        }
        for _ in 0..=(MAX_PRIVATE_SLOT / PRIVATE_SLOT_ALIGNMENT) {
            let Some(block) = current else { break };
            let b = self.store.block(resource, block)?;
            if b.flags != POOL_CONTROL || b.len != CONTROL_BYTES {
                return Err(Error::Corrupt("private pool control"));
            }
            let mut bytes = [0; CONTROL_BYTES as usize];
            self.store
                .memory
                .read(block.offset + BLOCK_HEADER, &mut bytes)?;
            if get64(&bytes, 0) != CONTROL_MAGIC {
                return Err(Error::Corrupt("private pool magic"));
            }
            if get64(&bytes, 8) == slot_stride {
                if self.private_pools.len() >= 128 {
                    self.private_pools.pop_first();
                }
                self.private_pools.insert((resource, slot_stride), block);
                return Ok(block);
            }
            current = id_at(&bytes, 16);
        }
        if current.is_some() {
            return Err(Error::Corrupt("private pool registry"));
        }
        let previous = self.descriptor_field(resource, false, |d| d.pools)?;
        let mut bytes = [0; CONTROL_BYTES as usize];
        put64(&mut bytes, 0, CONTROL_MAGIC);
        put64(&mut bytes, 8, slot_stride);
        put_id(&mut bytes, 16, previous);
        let control = self.allocate_initialized(resource, CONTROL_BYTES, &bytes)?;
        self.promote_pool(resource, control, POOL_CONTROL)?;
        // Allocation changed the backing head and revision; do not overwrite
        // them with a descriptor retained from before allocation.
        let mut d = self.descriptor(resource, false)?;
        d.pools = Some(control);
        self.save_descriptor(resource, &d)?;
        if self.private_pools.len() >= 128 {
            self.private_pools.pop_first();
        }
        self.private_pools.insert((resource, slot_stride), control);
        Ok(control)
    }
    // Caller has admitted an active resource. Class controls cannot be freed
    // or overwritten while that resource is live; only their identity is cached.
    fn admit_pool_control(
        &mut self,
        resource: ResourceId,
        control: BlockId,
        slot_stride: u64,
        storage: Storage,
    ) -> Result<()> {
        if self.private_pools.get(&(resource, slot_stride)) == Some(&control) {
            return Ok(());
        }
        if Storage::of_address(control.offset) != storage {
            return Err(Error::StaleHandle);
        }
        let arena = self.store.live_arena(control.offset)?;
        // A live start lies in a grown MIN_BLOCK extent, making this bounded
        // preflight readable. The exact control length is checked below before
        // interpreting its class prefix. One fused read avoids a second stable
        // request solely to establish the cache's class identity.
        let mut bytes = [0; BLOCK_HEADER as usize + 16];
        self.store.memory.read(control.offset, &mut bytes)?;
        let block = self.store.decode_block(control.offset, arena, &bytes)?;
        if block.incarnation != control.incarnation {
            return Err(Error::StaleHandle);
        }
        if block.resource != resource {
            return Err(Error::WrongOwner);
        }
        if block.flags != POOL_CONTROL || block.len != CONTROL_BYTES {
            return Err(Error::Corrupt("private slot control"));
        }
        if get64(&bytes, BLOCK_HEADER as usize) != CONTROL_MAGIC
            || get64(&bytes, BLOCK_HEADER as usize + 8) != slot_stride
        {
            return Err(Error::Corrupt("private slot control class"));
        }
        if self.private_pools.len() >= 128 {
            self.private_pools.pop_first();
        }
        self.private_pools.insert((resource, slot_stride), control);
        Ok(())
    }
    fn pool_slab(&self, address: u64) -> Result<Slab> {
        let mut bytes = [0; SLAB_META as usize];
        self.store.memory.read(address + BLOCK_HEADER, &mut bytes)?;
        Slab::decode(&bytes)
    }
    fn add_available(&mut self, control: BlockId, slab: u64) -> Result<()> {
        let head = self
            .store
            .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?;
        self.u64(slab + BLOCK_HEADER + S_PREV, 0)?;
        self.u64(slab + BLOCK_HEADER + S_NEXT, head)?;
        if head != 0 {
            self.u64(head + BLOCK_HEADER + S_PREV, slab)?;
        }
        self.u64(control.offset + BLOCK_HEADER + C_AVAILABLE, slab)
    }
    fn remove_available(&mut self, control: BlockId, address: u64, slab: Slab) -> Result<()> {
        if slab.prev == 0 {
            if self
                .store
                .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?
                != address
            {
                return Err(Error::Corrupt("private available head"));
            }
            self.u64(control.offset + BLOCK_HEADER + C_AVAILABLE, slab.next)?;
        } else {
            self.u64(slab.prev + BLOCK_HEADER + S_NEXT, slab.next)?;
        }
        if slab.next != 0 {
            self.u64(slab.next + BLOCK_HEADER + S_PREV, slab.prev)?;
        }
        self.u64(address + BLOCK_HEADER + S_PREV, 0)?;
        self.u64(address + BLOCK_HEADER + S_NEXT, 0)
    }
    fn pool_revision(&mut self, resource: ResourceId) -> Result<()> {
        self.publish_blocks(resource, &[], None)
    }
    pub(super) fn allocate_private(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
    ) -> Result<u64> {
        self.allocate_private_refill(resource, len, prefix, None)
    }
    pub(super) fn allocate_private_refill(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
        refill: Option<PrivatePoolRefill>,
    ) -> Result<u64> {
        if prefix.len() as u64 > len {
            return Err(Error::Bounds);
        }
        let slot_stride = stride(len)?;
        let control = self.pool_control(resource, slot_stride)?;
        let mut address = self.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?;
        if address == 0 {
            address = self
                .store
                .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?;
            if address != 0 {
                self.remove_available(control, address, self.pool_slab(address)?)?;
                self.u64(control.offset + BLOCK_HEADER + C_ACTIVE, address)?;
            }
        }
        if address == 0 {
            let capacity = MAX_PRIVATE_SLOT / slot_stride;
            let mut bytes = [0; SLAB_META as usize];
            put64(&mut bytes, 0, SLAB_MAGIC);
            put_id(&mut bytes, 8, Some(control));
            put64(&mut bytes, 24, mask(capacity));
            put64(&mut bytes, 32, capacity);
            put64(&mut bytes, 40, slot_stride);
            let domain = if let Some(refill) = refill {
                let hinted_at = control.offset + BLOCK_HEADER + C_HINTED;
                if self.store.u64(hinted_at)? != 0 {
                    Some(AllocationGroup {
                        resource,
                        block: control,
                    })
                } else if refill != PrivatePoolRefill::Slab {
                    self.u64(hinted_at, 1)?;
                    Some(AllocationGroup {
                        resource,
                        block: control,
                    })
                } else {
                    None
                }
            } else {
                None
            };
            let mut descriptor = self.descriptor(resource, false)?;
            let offset = if let Some(domain) = domain {
                self.take_pool_chunk(descriptor.storage, domain, refill.unwrap())?
            } else {
                let offset = self.take_free_chunk(descriptor.storage, POOL_ORDER, None)?;
                self.add(H_POOL_RESERVED, SLAB_BYTES)?;
                offset
            };
            // Unclaimed slots have no read authority. Initialize only metadata;
            // every claim below clears its entire slot before returning it.
            let block = self.initialize_backing(
                resource,
                SLAB_BYTES - BLOCK_HEADER,
                offset,
                POOL_ORDER,
                domain,
                &bytes,
                SLAB_META,
            )?;
            self.link_allocation(resource, block, &mut descriptor)?;
            self.promote_pool(resource, block, POOL_SLAB)?;
            address = block.offset;
            self.u64(control.offset + BLOCK_HEADER + C_ACTIVE, address)?;
        }
        let slab = self.pool_slab(address)?;
        if slab.control != control
            || slab.stride != slot_stride
            || slab.free == 0
            || slab.prev != 0
            || slab.next != 0
        {
            return Err(Error::Corrupt("private active slab"));
        }
        let slot = u64::from(slab.free.trailing_zeros());
        let remaining = slab.free & !(1 << slot);
        self.u64(address + BLOCK_HEADER + S_FREE, remaining)?;
        if remaining == 0 {
            self.u64(control.offset + BLOCK_HEADER + C_ACTIVE, 0)?;
        }
        if self.store.u64(control.offset + BLOCK_HEADER + C_EMPTY)? == address {
            self.u64(control.offset + BLOCK_HEADER + C_EMPTY, 0)?;
        }
        let payload = address + BLOCK_HEADER + SLAB_META + slot * slot_stride;
        self.initialize_payload(payload, slot_stride, prefix)?;
        self.add_counters(H_PRIVATE_SLOTS, 1, slot_stride)?;
        self.pool_revision(resource)?;
        Ok(payload)
    }
    // Allocation has admitted an active resource, whose pool control cannot be
    // released. Its identity isolates these private buddy lists but is never
    // accepted by public AllocationGroup admission. Retired release is separate
    // and does not follow a possibly reclaimed control.
    fn take_pool_chunk(
        &mut self,
        storage: Storage,
        domain: AllocationGroup,
        refill: PrivatePoolRefill,
    ) -> Result<u64> {
        let mut available = POOL_ORDER;
        while available < POOL_RETURN_ORDER
            && self
                .store
                .u64(Store::<M>::group_head(storage, Some(domain), available))?
                == 0
        {
            available += 1;
        }
        if available < POOL_RETURN_ORDER {
            return self.take_free_chunk_at(storage, POOL_ORDER, available, Some(domain));
        }
        let order = refill.order();
        let offset = self.take_free_chunk(storage, order, None)?;
        self.add(H_POOL_RESERVED, MIN_BLOCK << order)?;
        // Splitting order8 publishes only order7..4 siblings. These lists never
        // contain order8, so no helper reads a head beyond this control's104B.
        self.split_free_chunk(offset, POOL_ORDER, order, Some(domain))
    }

    fn trim_pool_fragment(&mut self, domain: AllocationGroup) -> Result<bool> {
        for order in (POOL_ORDER..POOL_RETURN_ORDER).rev() {
            let offset = self.store.u64(Store::<M>::group_head(
                Storage::of_address(domain.block.offset),
                Some(domain),
                order,
            ))?;
            if offset != 0 {
                self.free_remove_in(offset, order, Some(domain))?;
                self.sub(H_POOL_RESERVED, MIN_BLOCK << order)?;
                self.release_chunk(offset, order, None)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn release_pool_allocation(
        &mut self,
        id: BlockId,
        block: &Block,
        retired: bool,
    ) -> Result<()> {
        if retired {
            // Retired resources cannot allocate again. Release directly to
            // shared space without following a possibly reclaimed pool control.
            // Its remaining free fragments are drained before control release.
            self.sub(H_POOL_RESERVED, SLAB_BYTES)?;
            return self.release_chunk(id.offset, block.order, None);
        }
        // A live resource's pool controls cannot be publicly released. Its
        // immutable backing header therefore pins this exact owning control.
        let domain = block
            .group
            .ok_or(Error::Corrupt("missing private pool domain"))?;
        let (offset, order) = self.coalesce_chunk(id.offset, block.order, Some(domain))?;
        if order >= POOL_RETURN_ORDER {
            self.sub(H_POOL_RESERVED, MIN_BLOCK << order)?;
            self.release_chunk(offset, order, None)?;
        } else {
            self.free_push_in(offset, order, Some(domain))?;
            // A released slab adds4KiB; returning the largest fragment removes
            // at least4KiB, bounding free private fragments even after sparse
            // shrinkage across many old refill extents.
            self.trim_pool_fragment(domain)?;
        }
        Ok(())
    }

    pub(super) fn pool_control_ready(
        &mut self,
        resource: ResourceId,
        control: BlockId,
    ) -> Result<bool> {
        if self.store.u64(control.offset + BLOCK_HEADER + C_HINTED)? == 0 {
            return Ok(true);
        }
        // One fragment per reclaim step. Retired slabs return directly to shared
        // space, so they do not depend on this control's continued existence.
        Ok(!self.trim_pool_fragment(AllocationGroup {
            resource,
            block: control,
        })?)
    }

    pub(super) fn release_private(&mut self, resource: ResourceId, payload: u64) -> Result<()> {
        self.release_private_batch(resource, &[payload])
    }
    pub(super) fn release_private_batch(
        &mut self,
        resource: ResourceId,
        payloads: &[u64],
    ) -> Result<()> {
        if payloads.is_empty() {
            return Ok(());
        }
        let storage = self.descriptor_field(resource, false, |d| d.storage)?;
        let mut bytes = 0u64;
        for &payload in payloads {
            let stride = self.release_private_slot_admitted(resource, payload, storage)?;
            bytes = bytes.checked_add(stride).ok_or(Error::Overflow)?;
        }
        // No caller observes the intermediate totals. Slot liveness and slab
        // transitions are immediate; a reclaimed empty slab accounts for zero
        // live slots. Publish aggregate counters and invalidate cursors before
        // returning, including when the final slot retained a warm empty slab.
        self.sub_counters(H_PRIVATE_SLOTS, payloads.len() as u64, bytes)?;
        self.pool_revision(resource)
    }
    fn release_private_slot_admitted(
        &mut self,
        resource: ResourceId,
        payload: u64,
        storage: Storage,
    ) -> Result<u64> {
        if Storage::of_address(payload) != storage {
            return Err(Error::WrongOwner);
        }
        // Slab alignment is relative to arena data, never absolute memory zero.
        let arena = self.store.arena(payload)?;
        let address = arena.data + (arena.relative & !(SLAB_BYTES - 1));
        let block = self.store.raw_block(address)?;
        if block.resource != resource {
            return Err(Error::WrongOwner);
        }
        if block.flags != POOL_SLAB || MIN_BLOCK << block.order != SLAB_BYTES {
            return Err(Error::WrongKind);
        }
        let slab = self.pool_slab(address)?;
        let relative_slot = payload
            .checked_sub(address + BLOCK_HEADER + SLAB_META)
            .ok_or(Error::Bounds)?;
        if relative_slot % slab.stride != 0 {
            return Err(Error::Bounds);
        }
        let slot = relative_slot / slab.stride;
        if slot >= slab.capacity || slab.free & (1 << slot) != 0 {
            return Err(Error::StaleHandle);
        }
        self.admit_pool_control(resource, slab.control, slab.stride, storage)?;
        let free = slab.free | (1 << slot);
        self.u64(address + BLOCK_HEADER + S_FREE, free)?;
        if slab.free == 0 {
            self.add_available(slab.control, address)?;
        }
        if free == mask(slab.capacity) {
            let empty_at = slab.control.offset + BLOCK_HEADER + C_EMPTY;
            if self.store.u64(empty_at)? == 0 {
                self.u64(empty_at, address)?;
            } else {
                // One warm empty slab is enough. Shrinking a live resource
                // returns every excess empty backing immediately to the buddy
                // allocator; a prior high-water mark cannot pin them forever.
                let active_at = slab.control.offset + BLOCK_HEADER + C_ACTIVE;
                if self.store.u64(active_at)? == address {
                    self.u64(active_at, 0)?;
                } else {
                    self.remove_available(slab.control, address, self.pool_slab(address)?)?;
                }
                self.free_member(
                    resource,
                    BlockId {
                        offset: address,
                        incarnation: block.incarnation,
                    },
                    true,
                )?;
            }
        }
        Ok(slab.stride)
    }
    pub(super) fn account_pool_backing_free(&mut self, id: BlockId, block: &Block) -> Result<()> {
        if block.flags == POOL_SLAB {
            // Slab accounting is self-contained. Retired backing release never
            // follows a class control that may already have been reclaimed.
            let slab = self.pool_slab(id.offset)?;
            self.sub_counters(H_PRIVATE_SLOTS, slab.live(), slab.live() * slab.stride)?;
            if block.group.is_none() {
                self.sub(H_POOL_RESERVED, SLAB_BYTES)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{HybridMemory, VecMemory};

    fn private_spare<M: Memory>(write: &Write<'_, M>, resource: ResourceId) -> Result<u64> {
        let mut materialized = 0;
        let mut head = write.descriptor(resource, true)?.head;
        while let Some(id) = head {
            let block = write.store.raw_block(id.offset)?;
            if block.flags == POOL_SLAB {
                materialized += SLAB_BYTES;
            }
            head = if block.next == 0 {
                None
            } else {
                Some(BlockId {
                    offset: block.next,
                    incarnation: write.store.raw_block(block.next)?.incarnation,
                })
            };
        }
        // These focused fixtures use exactly one private-pool resource.
        Ok(write.store.u64(H_POOL_RESERVED)? - materialized)
    }

    #[test]
    fn hinted_retirement_drains_tail_then_can_release_control_before_slabs() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(930);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let resource = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(96, 7)?;
                for _ in 0..17 {
                    write.alloc_private_with_refill(
                        resource,
                        MAX_PRIVATE_SLOT,
                        b"live",
                        PrivatePoolRefill::SixteenSlabs,
                    )?;
                }
                Ok(resource)
            })?;
            assert_eq!(store.stats()?.pool_reserved_bytes, 32 * SLAB_BYTES);
            store.write(owner, |write| {
                let control = write.descriptor(resource, false)?.pools.unwrap();
                write.retire(resource)?;
                while !write.pool_control_ready(resource, control)? {}
                assert_eq!(write.store.u64(H_POOL_RESERVED)?, 17 * SLAB_BYTES);
                write.free_member(resource, control, true)?;
                while write.reclaim_step(1)? != 0 {}
                Ok(())
            })?;
            assert_eq!(store.stats()?.private_slots, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 0);
            assert_eq!(store.stats()?.live_resources, 0);
            assert_eq!(store.stats()?.retired_resources, 0);
        }
        Ok(())
    }

    #[test]
    fn ordinary_and_hinted_refills_can_share_a_class_without_reinterpreting_slabs() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(929);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let resource = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(95, 7)?;
                let grouped = write.alloc_private_with_refill(
                    resource,
                    MAX_PRIVATE_SLOT,
                    b"grouped",
                    PrivatePoolRefill::FourSlabs,
                )?;
                let ordinary = write.alloc_private(resource, MAX_PRIVATE_SLOT, b"ordinary")?;
                let consumed = write.alloc_private_with_refill(
                    resource,
                    MAX_PRIVATE_SLOT,
                    b"consumed",
                    PrivatePoolRefill::Slab,
                )?;
                let backing = |slot| {
                    let arena = write.store.arena(slot)?;
                    write
                        .store
                        .raw_block(arena.data + (arena.relative & !(SLAB_BYTES - 1)))
                };
                let group = backing(grouped)?.group.expect("hinted backing has a group");
                assert_eq!(backing(ordinary)?.group, None);
                assert_eq!(backing(consumed)?.group, Some(group));
                assert_eq!(write.store.u64(H_GROUP_RESERVED)?, 0);
                assert_eq!(write.store.u64(H_POOL_RESERVED)?, 5 * SLAB_BYTES);
                // SAFETY: these are three distinct, live, unpublished fixture slots.
                unsafe {
                    write.free_private_slots(resource, &[grouped, ordinary, consumed])?;
                }
                Ok(resource)
            })?;
            assert_eq!(store.stats()?.private_slots, 0);
            assert!(store.stats()?.pool_reserved_bytes <= 4 * SLAB_BYTES);
            store = Store::open(store.into_memory())?;
            store.write(owner, |write| write.retire(resource))?;
            while store.stats()?.retired_resources != 0 {
                assert_eq!(store.write(owner, |write| write.reclaim_step(1))?, 1);
            }
            assert_eq!(store.stats()?.allocation_groups, 0);
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 0);
        }
        Ok(())
    }

    #[test]
    fn hinted_refill_is_lazy_reuses_slots_and_survives_reopen() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(927);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let resource = store.write(owner, |write| {
                write.set_storage(storage)?;
                write.create(92, 7)
            })?;
            assert_eq!(store.stats()?.allocation_groups, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 0);
            let mut slots = store.write(owner, |write| {
                (0..5)
                    .map(|i| {
                        write.alloc_private_with_refill(
                            resource,
                            776,
                            &[i],
                            PrivatePoolRefill::Slab,
                        )
                    })
                    .collect::<Result<Vec<_>>>()
            })?;
            assert_eq!(store.stats()?.allocation_groups, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, SLAB_BYTES);
            slots.push(store.write(owner, |write| {
                write.alloc_private_with_refill(resource, 776, &[5], PrivatePoolRefill::FourSlabs)
            })?);
            assert_eq!(store.stats()?.allocation_groups, 0);
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 5 * SLAB_BYTES);
            store = Store::open(store.into_memory())?;
            store.write(owner, |write| {
                for i in 6..25 {
                    slots.push(write.alloc_private_with_refill(
                        resource,
                        776,
                        &[i],
                        PrivatePoolRefill::SixteenSlabs,
                    )?);
                }
                Ok(())
            })?;
            // The saved four-slab batch is consumed before a larger preference
            // obtains another extent. A changed preference never changes slots.
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 5 * SLAB_BYTES);
            slots.push(store.write(owner, |write| {
                write.alloc_private_with_refill(
                    resource,
                    776,
                    &[25],
                    PrivatePoolRefill::SixteenSlabs,
                )
            })?);
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 21 * SLAB_BYTES);
            let before = store.stats()?;
            store.write(owner, |write| {
                // SAFETY: this fixture owns these unpublished live private links.
                unsafe {
                    write.free_private_slot(resource, slots[0])?;
                }
                let reused = write.alloc_private_with_refill(
                    resource,
                    776,
                    b"reused",
                    PrivatePoolRefill::SixteenSlabs,
                )?;
                // The current slab is consumed before the older reusable slab.
                assert_ne!(reused, slots[0]);
                slots[0] = reused;
                Ok(())
            })?;
            assert_eq!(
                store.stats()?.group_reserved_bytes,
                before.group_reserved_bytes
            );
            assert_eq!(
                store.stats()?.pool_reserved_bytes,
                before.pool_reserved_bytes
            );
            store = Store::open(store.into_memory())?;
            store.read(owner, |read| {
                read.meta(resource)?;
                for (i, &slot) in slots.iter().enumerate() {
                    let mut bytes = [0xff; 776];
                    // SAFETY: persisted fixture links remain live and own 776 bytes.
                    unsafe {
                        read.read_private_block(resource, slot, 0, &mut bytes)?;
                    }
                    if i == 0 {
                        assert_eq!(&bytes[..6], b"reused");
                        assert!(bytes[6..].iter().all(|&b| b == 0));
                    } else {
                        assert_eq!(bytes[0], i as u8);
                        assert!(bytes[1..].iter().all(|&b| b == 0));
                    }
                }
                Ok(())
            })?;
            store.write(owner, |write| write.retire(resource))?;
            while store.stats()?.retired_resources != 0 {
                assert_eq!(store.write(owner, |write| write.reclaim_step(1))?, 1);
                store = Store::open(store.into_memory())?;
            }
            let stats = store.stats()?;
            assert_eq!(stats.allocation_groups, 0);
            assert_eq!(stats.group_reserved_bytes, 0);
            assert_eq!(stats.private_slots, 0);
            assert_eq!(stats.pool_reserved_bytes, 0);
        }
        Ok(())
    }

    #[test]
    fn hinted_pool_shrink_bounds_spare_fragments_and_preserves_other_resources() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(928);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, other, sentinel, slots) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(93, 7)?;
                let other = write.create(94, 7)?;
                let sentinel = write.alloc_initialized(other, 48, &[0xc7; 48])?;
                let slots = (0..321)
                    .map(|_| {
                        write.alloc_private_with_refill(
                            resource,
                            MAX_PRIVATE_SLOT,
                            b"slot",
                            PrivatePoolRefill::SixteenSlabs,
                        )
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok((resource, other, sentinel, slots))
            })?;
            // One live slot per backing slab makes sparse, fragmented shrinkage
            // explicit rather than testing only conveniently adjacent frees.
            let mut survivors = Vec::new();
            for (i, &slot) in slots.iter().enumerate() {
                if i % 16 == 0 {
                    survivors.push(slot);
                    continue;
                }
                store.write(owner, |write| {
                    let before = private_spare(write, resource)?;
                    // SAFETY: fixture links are distinct current live slots.
                    unsafe {
                        write.free_private_slot(resource, slot)?;
                    }
                    let after = private_spare(write, resource)?;
                    assert!(after <= before);
                    assert!(after < 16 * SLAB_BYTES);
                    Ok(())
                })?;
            }
            store = Store::open(store.into_memory())?;
            store.write(owner, |write| {
                for slot in survivors {
                    // SAFETY: these are the remaining live fixture links.
                    unsafe {
                        write.free_private_slot(resource, slot)?;
                    }
                }
                Ok(())
            })?;
            assert_eq!(store.stats()?.private_slots, 0);
            assert!(store.stats()?.pool_reserved_bytes <= 16 * SLAB_BYTES);
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            store.read(owner, |read| {
                let mut bytes = [0; 48];
                read.read_block(other, sentinel, 0, &mut bytes)?;
                assert_eq!(bytes, [0xc7; 48]);
                Ok(())
            })?;
            store.write(owner, |write| write.retire(resource))?;
            while store.stats()?.retired_resources != 0 {
                assert_eq!(store.write(owner, |write| write.reclaim_step(1))?, 1);
            }
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            assert_eq!(store.stats()?.allocation_groups, 0);
            assert_eq!(store.stats()?.pool_reserved_bytes, 0);
        }
        Ok(())
    }

    #[test]
    fn promoted_pool_metadata_revokes_cached_public_payload_authority() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(711);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(77, 88)?;
                let control = write.alloc(resource, CONTROL_BYTES)?;
                let mut meta = write.meta(resource)?;
                meta.root = Some(control);
                meta.len = CONTROL_BYTES;
                write.set_meta(resource, meta.clone())?;
                let layout = ObjectType {
                    kind: 77,
                    schema: 88,
                    size: CONTROL_BYTES as usize,
                };
                write.object(resource, layout)?; // cache both allocation and object
                write.promote_pool(resource, control, POOL_CONTROL)?;
                assert!(matches!(
                    write.object(resource, layout),
                    Err(Error::WrongKind)
                ));
                assert_eq!(
                    write.publish_blocks(
                        resource,
                        &[BlockWrite {
                            block: control,
                            offset: 0,
                            data: b"x"
                        }],
                        None
                    ),
                    Err(Error::WrongKind)
                );
                assert_eq!(
                    write.free_member(resource, control, false),
                    Err(Error::WrongKind)
                );
                // Also test root installation after a control has been promoted.
                meta.root = None;
                write.update_meta(resource, meta.clone())?;
                meta.root = Some(control);
                assert_eq!(write.update_meta(resource, meta), Err(Error::WrongKind));
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn slab_retirement_does_not_follow_a_reclaimed_control() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(712);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let resource = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(78, 89)?;
                for _ in 0..40 {
                    write.alloc_private(resource, 272, b"live")?;
                }
                Ok(resource)
            })?;
            assert_eq!(store.stats()?.private_slots, 40);
            store.write(owner, |write| {
                let control = write.descriptor(resource, false)?.pools.unwrap();
                write.retire(resource)?;
                // Deliberately reclaim control before its slabs: accounting
                // must remain correct even if a different list order is used.
                write.free_member(resource, control, true)?;
                while write.reclaim_step(1)? != 0 {}
                Ok(())
            })?;
            let stats = store.stats()?;
            assert_eq!(
                (
                    stats.private_slots,
                    stats.private_slot_bytes,
                    stats.pool_reserved_bytes
                ),
                (0, 0, 0)
            );
            assert_eq!((stats.live_resources, stats.retired_resources), (0, 0));
        }
        Ok(())
    }

    #[test]
    fn slab_address_resolution_works_after_first_arena() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(713);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(79, 90)?;
                let mut slots = Vec::new();
                for _ in 0..4000 {
                    slots.push(write.alloc_private(resource, 272, b"value")?);
                }
                let arenas: std::collections::BTreeSet<_> = slots
                    .iter()
                    .map(|slot| write.store.arena(*slot).map(|arena| arena.data))
                    .collect::<Result<_>>()?;
                assert!(arenas.len() > 1);
                for slot in slots {
                    unsafe {
                        write.free_private_slot(resource, slot)?;
                    }
                }
                Ok(())
            })?;
            let stats = store.stats()?;
            assert_eq!(
                (
                    stats.private_slots,
                    stats.private_slot_bytes,
                    stats.pool_reserved_bytes
                ),
                (0, 0, SLAB_BYTES)
            );
        }
        Ok(())
    }
    #[test]
    fn valid_looking_slot_bytes_do_not_create_public_allocation_authority() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(714);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(80, 91)?;
                let payload = write.alloc_private(resource, 512, &[])?;
                let forged_delta = MIN_BLOCK - (payload % MIN_BLOCK);
                let forged = BlockId {
                    offset: payload + forged_delta,
                    incarnation: 12345,
                };
                let arena = write.store.arena(forged.offset)?;
                assert_eq!(arena.relative % MIN_BLOCK, 0);
                let mut header = [0; BLOCK_HEADER as usize];
                put64(&mut header, B_INC as usize, forged.incarnation);
                put64(&mut header, B_SLOT as usize, resource.slot);
                put64(&mut header, B_SERIAL as usize, resource.serial);
                header[B_LEN as usize..B_LEN as usize + 4].copy_from_slice(&8u32.to_le_bytes());
                unsafe {
                    write.write_private_blocks(
                        resource,
                        &[PrivateWrite {
                            address: payload,
                            offset: forged_delta,
                            data: &header,
                        }],
                        None,
                    )?;
                }
                assert_eq!(write.block_len(resource, forged), Err(Error::StaleHandle));
                assert_eq!(
                    write.free_member(resource, forged, false),
                    Err(Error::StaleHandle)
                );
                unsafe {
                    write.free_private_slot(resource, payload)?;
                }
                Ok(())
            })?;
        }
        Ok(())
    }
    #[test]
    fn unclaimed_reused_slab_bytes_are_not_public_payload() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(715);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, backing) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(81, 92)?;
                write.pool_control(resource, 64)?;
                let dirty = write.alloc_initialized(
                    resource,
                    SLAB_BYTES - BLOCK_HEADER,
                    &vec![0xaa; (SLAB_BYTES - BLOCK_HEADER) as usize],
                )?;
                write.free(resource, dirty)?;
                let payload = write.alloc_private(resource, 64, &[])?;
                let arena = write.store.arena(payload)?;
                let address = arena.data + (arena.relative & !(SLAB_BYTES - 1));
                assert_eq!(address, dirty.offset, "fixture reuses the dirty backing");
                let backing = BlockId {
                    offset: address,
                    incarnation: write.store.raw_block(address)?.incarnation,
                };
                let mut unclaimed = [0; 8];
                write.store.memory.read(payload + 64, &mut unclaimed)?;
                assert_eq!(
                    unclaimed, [0xaa; 8],
                    "unclaimed slot is deliberately not initialized"
                );
                assert_eq!(write.block_len(resource, backing), Err(Error::WrongKind));
                assert_eq!(
                    write.read_block(resource, backing, SLAB_META + 64, &mut unclaimed),
                    Err(Error::WrongKind)
                );
                assert_eq!(
                    write.with_read_bytes(
                        resource,
                        backing,
                        Some((SLAB_META + 64, 8)),
                        &mut |_| panic!("private backing cannot be lent")
                    ),
                    Err(Error::WrongKind)
                );
                assert_eq!(
                    write.with_bounded_block_bytes(
                        resource,
                        backing,
                        0,
                        SLAB_BYTES,
                        &mut |_| panic!("private backing cannot be lent")
                    ),
                    Err(Error::WrongKind)
                );
                let second = write.alloc_private(resource, 64, &[])?;
                assert_eq!(second, payload + 64);
                unsafe {
                    write.read_private_block(resource, second, 0, &mut unclaimed)?;
                }
                assert_eq!(unclaimed, [0; 8], "claim clears previously dirty bytes");
                Ok((resource, backing))
            })?;
            let store = Store::open(store.into_memory())?;
            store.read(owner, |read| {
                assert_eq!(read.block_len(resource, backing), Err(Error::WrongKind));
                assert_eq!(
                    read.read_block(resource, backing, SLAB_META + 64, &mut [0; 8]),
                    Err(Error::WrongKind)
                );
                assert_eq!(
                    read.with_read_bytes(
                        resource,
                        backing,
                        Some((SLAB_META + 64, 8)),
                        &mut |_| panic!("pool backing cannot be lent publicly")
                    ),
                    Err(Error::WrongKind)
                );
                Ok(())
            })?;
        }
        Ok(())
    }
    #[test]
    fn active_slab_is_not_dirtied_when_full_slabs_become_reusable() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(716);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, control, slots) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(82, 93)?;
                let slots = (0..29)
                    .map(|_| write.alloc_private(resource, 272, b"value"))
                    .collect::<Result<Vec<_>>>()?;
                let control = write.pool_control(resource, 272)?;
                let active = write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?;
                assert_eq!(active + BLOCK_HEADER + SLAB_META, slots[28]);
                let mut before = [0; SLAB_BYTES as usize];
                write.store.memory.read(active, &mut before)?;
                unsafe {
                    write.free_private_slot(resource, slots[0])?;
                    write.free_private_slot(resource, slots[14])?;
                }
                let mut after = [0; SLAB_BYTES as usize];
                write.store.memory.read(active, &mut after)?;
                assert_eq!(
                    before, after,
                    "freeing old full slabs must not change the active tail"
                );
                assert_eq!(write.pool_slab(active)?.prev, 0);
                assert_eq!(write.pool_slab(active)?.next, 0);
                Ok((resource, control, slots))
            })?;
            let mut store = Store::open(store.into_memory())?;
            store.write(owner, |write| {
                // Fill the active slab, then adopt each reusable slab. Each has
                // one free slot, so both adoptions become full immediately.
                for _ in 0..13 {
                    write.alloc_private(resource, 272, &[])?;
                }
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?,
                    0
                );
                assert_eq!(write.alloc_private(resource, 272, &[])?, slots[14]);
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?,
                    0
                );
                assert_eq!(write.alloc_private(resource, 272, &[])?, slots[0]);
                assert_eq!(
                    write
                        .store
                        .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?,
                    0
                );
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn active_and_listed_empty_slabs_share_one_retention_budget() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(717);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, control) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(83, 94)?;
                let slots = (0..29)
                    .map(|_| write.alloc_private(resource, 272, b"value"))
                    .collect::<Result<Vec<_>>>()?;
                let control = write.pool_control(resource, 272)?;
                // First leave an empty listed slab, then empty another listed
                // slab, then empty the active slab. Only the first may remain.
                for slot in &slots {
                    unsafe {
                        write.free_private_slot(resource, *slot)?;
                    }
                }
                let empty = write.store.u64(control.offset + BLOCK_HEADER + C_EMPTY)?;
                assert_ne!(empty, 0);
                assert_eq!(
                    write
                        .store
                        .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?,
                    empty
                );
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?,
                    0
                );
                Ok((resource, control))
            })?;
            assert_eq!(store.stats()?.pool_reserved_bytes, SLAB_BYTES);
            let mut store = Store::open(store.into_memory())?;
            store.write(owner, |write| {
                let slot = write.alloc_private(resource, 272, &[])?;
                let active = write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?;
                assert_ne!(active, 0);
                assert_eq!(
                    write
                        .store
                        .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?,
                    0
                );
                unsafe {
                    write.free_private_slot(resource, slot)?;
                }
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_EMPTY)?,
                    active
                );
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?,
                    active
                );
                Ok(())
            })?;
            assert_eq!(store.stats()?.pool_reserved_bytes, SLAB_BYTES);
        }
        Ok(())
    }

    #[test]
    fn capacity_one_slabs_cycle_between_full_and_reusable() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(718);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, control, first, second) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(84, 95)?;
                let first = write.alloc_private(resource, MAX_PRIVATE_SLOT, b"first")?;
                let second = write.alloc_private(resource, MAX_PRIVATE_SLOT, b"second")?;
                let control = write.pool_control(resource, MAX_PRIVATE_SLOT)?;
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?,
                    0
                );
                unsafe {
                    write.free_private_slot(resource, first)?;
                }
                Ok((resource, control, first, second))
            })?;
            let mut store = Store::open(store.into_memory())?;
            store.write(owner, |write| {
                assert_eq!(write.alloc_private(resource, MAX_PRIVATE_SLOT, &[])?, first);
                assert_eq!(
                    write.store.u64(control.offset + BLOCK_HEADER + C_ACTIVE)?,
                    0
                );
                assert_eq!(
                    write
                        .store
                        .u64(control.offset + BLOCK_HEADER + C_AVAILABLE)?,
                    0
                );
                unsafe {
                    write.free_private_slot(resource, first)?;
                    write.free_private_slot(resource, second)?;
                }
                write.retire(resource)?;
                while write.reclaim_step(1)? != 0 {}
                Ok(())
            })?;
            assert_eq!(
                (
                    store.stats()?.private_slots,
                    store.stats()?.pool_reserved_bytes
                ),
                (0, 0)
            );
        }
        Ok(())
    }

    #[test]
    fn private_release_control_cache_rejects_retirement_and_resource_reuse() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(720);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, slots) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(78, 89)?;
                let slots = [
                    write.alloc_private(resource, 64, b"one")?,
                    write.alloc_private(resource, 64, b"two")?,
                    write.alloc_private(resource, 64, b"three")?,
                ];
                Ok((resource, slots))
            })?;
            store.write(owner, |write| {
                assert_eq!(write.private_pools.get(&(resource, 64)), None);
                let control = write.descriptor(resource, false)?.pools.unwrap();
                write.release_private(resource, slots[0])?;
                assert_eq!(write.private_pools.get(&(resource, 64)), Some(&control));
                write.release_private(resource, slots[1])?;
                assert_eq!(
                    write.release_private(resource, slots[0]),
                    Err(Error::StaleHandle)
                );
                write.retire(resource)?;
                assert_eq!(
                    write.release_private(resource, slots[2]),
                    Err(Error::Retired)
                );
                while write.reclaim_step(1)? != 0 {}
                write.set_storage(storage)?;
                let replacement = write.create(78, 89)?;
                assert_eq!(replacement.slot, resource.slot);
                assert_ne!(replacement.serial, resource.serial);
                let slot = write.alloc_private(replacement, 64, b"replacement")?;
                assert_eq!(
                    write.release_private(resource, slots[2]),
                    Err(Error::StaleHandle)
                );
                write.release_private(replacement, slot)?;
                Ok(())
            })?;
            assert_eq!(store.stats()?.private_slots, 0);
        }
        Ok(())
    }

    #[test]
    fn private_release_requires_exact_control_and_class_on_cache_miss() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(721);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(78, 89)?;
                let foreign = write.create(78, 89)?;
                let slot = write.alloc_private(resource, 64, b"live")?;
                let control = *write.private_pools.get(&(resource, 64)).unwrap();
                write.alloc_private(resource, 128, b"other class")?;
                let other_class = *write.private_pools.get(&(resource, 128)).unwrap();
                write.alloc_private(foreign, 64, b"foreign")?;
                let other_owner = *write.private_pools.get(&(foreign, 64)).unwrap();
                let arena = write.store.arena(slot)?;
                let address = arena.data + (arena.relative & !(SLAB_BYTES - 1));
                let original_free = write.pool_slab(address)?.free;
                for (invalid, expected) in [
                    (other_owner, Error::WrongOwner),
                    (other_class, Error::Corrupt("private slot control class")),
                    (
                        BlockId {
                            incarnation: control.incarnation + 1,
                            ..control
                        },
                        Error::StaleHandle,
                    ),
                ] {
                    let mut bytes = [0; 16];
                    put_id(&mut bytes, 0, Some(invalid));
                    write.write(address + BLOCK_HEADER + 8, &bytes)?;
                    assert_eq!(write.release_private(resource, slot), Err(expected));
                    assert_eq!(write.pool_slab(address)?.free, original_free);
                    assert_eq!(write.private_pools.get(&(resource, 64)), Some(&control));
                }
                let mut bytes = [0; 16];
                put_id(&mut bytes, 0, Some(control));
                write.write(address + BLOCK_HEADER + 8, &bytes)?;
                write.release_private(resource, slot)?;
                Ok(())
            })?;
        }
        Ok(())
    }

    #[test]
    fn private_batch_failures_after_valid_releases_trap_and_restore_the_host_image() -> Result<()> {
        // Test the checked internal implementation directly: deliberately invalid
        // inputs here do not assert the public unsafe caller's live-slot contract.
        fn failed_message(
            store: &mut Store<HybridMemory<VecMemory, VecMemory>>,
            owner: OwnerId,
            resource: ResourceId,
            addresses: &[u64],
            expected: Error,
        ) -> Result<()> {
            let saved = store.memory().clone();
            let before_stats = store.stats()?;
            let before_meta = store.read(owner, |read| read.meta(resource))?;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                store.write(owner, |write| {
                    mutation(write, |write| {
                        write.release_private_batch(resource, addresses)
                    })
                })
            }));
            let payload = result.expect_err("persistent mutation failures must trap");
            assert_eq!(
                *payload.downcast::<Error>().expect("Store error trap"),
                expected
            );
            assert!(
                store.memory().retained().as_bytes() != saved.retained().as_bytes()
                    || store.memory().stable().as_bytes() != saved.stable().as_bytes(),
                "fixture must fail after an earlier valid release changed memory"
            );
            // Only this test host simulates IC whole-execution rollback.
            *store = Store::open(saved)?;
            assert_eq!(store.stats()?, before_stats);
            assert_eq!(store.read(owner, |read| read.meta(resource))?, before_meta);
            Ok(())
        }

        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(722);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, slots, foreign, wrong_tier, header, beyond_capacity) =
                store.write(owner, |write| {
                    write.set_storage(storage)?;
                    let resource = write.create(78, 89)?;
                    let slots = [
                        write.alloc_private(resource, 72, b"first")?,
                        write.alloc_private(resource, 72, b"keep")?,
                        write.alloc_private(resource, 72, b"stale")?,
                    ];
                    let other = write.create(78, 89)?;
                    let foreign = write.alloc_private(other, 72, b"foreign")?;
                    write.set_storage(if storage == Storage::Retained {
                        Storage::Stable
                    } else {
                        Storage::Retained
                    })?;
                    let other_tier = write.create(78, 89)?;
                    let wrong_tier = write.alloc_private(other_tier, 72, b"other tier")?;
                    let arena = write.store.arena(slots[0])?;
                    let address = arena.data + (arena.relative & !(SLAB_BYTES - 1));
                    let slab = write.pool_slab(address)?;
                    let header = address + BLOCK_HEADER;
                    let beyond_capacity =
                        address + BLOCK_HEADER + SLAB_META + slab.capacity * slab.stride;
                    write.release_private(resource, slots[2])?;
                    Ok((
                        resource,
                        slots,
                        foreign,
                        wrong_tier,
                        header,
                        beyond_capacity,
                    ))
                })?;
            for (bad, expected) in [
                (slots[0], Error::StaleHandle),
                (slots[2], Error::StaleHandle),
                (foreign, Error::WrongOwner),
                (wrong_tier, Error::WrongOwner),
                (slots[1] + 1, Error::Bounds),
                (header, Error::Bounds),
                (beyond_capacity, Error::StaleHandle),
            ] {
                failed_message(&mut store, owner, resource, &[slots[0], bad], expected)?;
                store.read(owner, |read| {
                    let mut bytes = [0; 5];
                    // Host rollback restored this exact allocated slot.
                    unsafe { read.read_private_block(resource, slots[0], 0, &mut bytes)? };
                    assert_eq!(&bytes, b"first");
                    Ok(())
                })?;
            }
            let large = store.write(owner, |write| {
                Ok([
                    write.alloc_private(resource, MAX_PRIVATE_SLOT, b"warm")?,
                    write.alloc_private(resource, MAX_PRIVATE_SLOT, b"excess")?,
                    write.alloc_private(resource, MAX_PRIVATE_SLOT, b"keep")?,
                ])
            })?;
            // The second release frees its entire backing. A duplicate must
            // still fail admission after that slab's live-start authority is gone.
            failed_message(
                &mut store,
                owner,
                resource,
                &[large[0], large[1], large[1]],
                Error::StaleHandle,
            )?;
            store.write(owner, |write| write.release_private_batch(resource, &large))?;
            assert_eq!(store.stats()?.private_slots, 4);
            assert_eq!(store.stats()?.private_slot_bytes, 4 * 72);
        }
        Ok(())
    }
}
