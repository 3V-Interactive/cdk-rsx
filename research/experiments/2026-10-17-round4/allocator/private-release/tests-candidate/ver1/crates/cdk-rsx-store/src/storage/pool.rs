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
const CONTROL_MAGIC: u64 = 0x504f4f4c43545231;
const SLAB_MAGIC: u64 = 0x504f4f4c534c4231;
const CONTROL_BYTES: u64 = 64;
const SLAB_BYTES: u64 = 4096;
const SLAB_META: u64 = 64;
const C_AVAILABLE: u64 = 32;
const C_EMPTY: u64 = 40;
// The current allocation slab is deliberately not on the reusable list. Freeing
// an old full slab must not dirty the distant, partially filled allocation tail.
const C_ACTIVE: u64 = 48;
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
            let mut descriptor = self.descriptor(resource, false)?;
            let order = allocation_order(SLAB_BYTES - BLOCK_HEADER)?;
            let offset = self.take_free_chunk(descriptor.storage, order, None)?;
            // Unclaimed slots have no read authority. Initialize only metadata;
            // every claim below clears its entire slot before returning it.
            let block = self.initialize_backing(
                resource,
                SLAB_BYTES - BLOCK_HEADER,
                offset,
                order,
                None,
                &bytes,
                SLAB_META,
            )?;
            self.link_allocation(resource, block, &mut descriptor)?;
            self.promote_pool(resource, block, POOL_SLAB)?;
            address = block.offset;
            self.u64(control.offset + BLOCK_HEADER + C_ACTIVE, address)?;
            self.add(H_POOL_RESERVED, SLAB_BYTES)?;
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
    pub(super) fn release_private(&mut self, resource: ResourceId, payload: u64) -> Result<()> {
        let storage = self.descriptor_field(resource, false, |d| d.storage)?;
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
        let control_block = self
            .store
            .block_in_storage(resource, slab.control, storage)?;
        if control_block.flags != POOL_CONTROL {
            return Err(Error::Corrupt("private slot control"));
        }
        let free = slab.free | (1 << slot);
        self.u64(address + BLOCK_HEADER + S_FREE, free)?;
        if slab.free == 0 {
            self.add_available(slab.control, address)?;
        }
        self.sub_counters(H_PRIVATE_SLOTS, 1, slab.stride)?;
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
        self.pool_revision(resource)
    }
    pub(super) fn account_pool_backing_free(&mut self, id: BlockId, block: &Block) -> Result<()> {
        if block.flags == POOL_SLAB {
            // A retired resource's class control may already be gone. Slab
            // accounting is self-contained and never follows that stale link.
            let slab = self.pool_slab(id.offset)?;
            self.sub_counters(H_PRIVATE_SLOTS, slab.live(), slab.live() * slab.stride)?;
            self.sub(H_POOL_RESERVED, SLAB_BYTES)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{HybridMemory, VecMemory};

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
}
