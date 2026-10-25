//! Resource-owned allocation groups. A group is a locality preference, not an IC
//! memory region, an access capability or a promise about physical page faults.
use super::*;

/// Collections choose a role; the store assigns the group's durable identity.
/// Every group has its own free fragments, including groups with the same role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum AllocationRole {
    General = 0,
    Index = 1,
    Payload = 2,
}

/// Opaque allocation-group identity. Its resource ownership and incarnation are
/// checked when used; callers never select global slot numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AllocationGroup {
    pub(super) resource: ResourceId,
    pub(super) block: BlockId,
}

impl AllocationGroup {
    /// Encode the local part in metadata owned by this group's same resource.
    /// These two words alone are not a globally qualified group identity.
    pub fn to_words(self) -> [u64; 2] {
        [self.block.offset, self.block.incarnation]
    }
    /// Reconstruct a group from local words and the owning persisted resource.
    /// Collection code must supply the resource from the same validated record;
    /// this is scoped decoding, not validation of an arbitrary global token.
    /// The complete resource/incarnation identity is checked on allocator use.
    pub fn from_words(resource: ResourceId, words: [u64; 2]) -> Result<Self> {
        if words[0] == 0 || words[1] == 0 {
            return Err(Error::StaleHandle);
        }
        Ok(Self {
            resource,
            block: BlockId {
                offset: words[0],
                incarnation: words[1],
            },
        })
    }
}

pub(super) const H_GROUP_RESERVED: u64 = 112;
pub(super) const H_GROUPS: u64 = 120;
pub(super) const GROUP_CONTROL: u64 = 1;
const GROUP_MAGIC: u64 = 0x47524f5550303031;
const GROUP_BYTES: u64 = 144; // fits one 256-byte allocation, including block header
const G_LIVE: u64 = 16;
const G_ALLOCATED: u64 = 24;
const G_RESERVED: u64 = 32;
const G_HEADS: u64 = 40;
// A group keeps only smaller free fragments. Refills create no free sibling
// at this order, and release returns every coalesced extent this large globally.
const GROUP_RETURN_ORDER: u64 = 8; // 64 KiB

impl<M: Memory> Store<M> {
    pub(super) fn group(&self, resource: ResourceId, group: AllocationGroup) -> Result<()> {
        self.check_identity(group.resource)?;
        if group.resource != resource {
            return Err(Error::WrongOwner);
        }
        let b = self.block(resource, group.block)?;
        self.group_header(group, &b)
    }
    /// Reuse placement from the caller's freshly validated resource descriptor.
    /// The allocation itself is still checked for tier, ownership and incarnation.
    pub(super) fn group_in_storage(
        &self,
        resource: ResourceId,
        group: AllocationGroup,
        storage: Storage,
    ) -> Result<()> {
        self.check_identity(group.resource)?;
        if group.resource != resource {
            return Err(Error::WrongOwner);
        }
        let b = self.block_in_storage(resource, group.block, storage, false)?;
        self.group_header(group, &b)
    }
    fn group_header(&self, group: AllocationGroup, b: &Block) -> Result<()> {
        if b.flags != GROUP_CONTROL || b.len != GROUP_BYTES || b.group.is_some() {
            return Err(Error::WrongKind);
        }
        if self.u64(group.block.offset + BLOCK_HEADER)? != GROUP_MAGIC
            || self.u64(group.block.offset + BLOCK_HEADER + 8)? > AllocationRole::Payload as u64
        {
            return Err(Error::Corrupt("allocation group"));
        }
        Ok(())
    }
    pub(super) fn group_head(storage: Storage, group: Option<AllocationGroup>, order: u64) -> u64 {
        group.map_or(
            match storage {
                Storage::Retained => FREE_HEADS,
                Storage::Stable => STABLE_FREE_HEADS,
            },
            |id| id.block.offset + BLOCK_HEADER + G_HEADS,
        ) + order * 8
    }
    pub(super) fn free_group(&self, offset: u64) -> Result<Option<BlockId>> {
        let mut bytes = [0; 16];
        self.memory.read(offset + B_GROUP, &mut bytes)?;
        Ok(id_at(&bytes, 0))
    }
}

impl<M: Memory> Write<'_, M> {
    pub(super) fn create_group(
        &mut self,
        resource: ResourceId,
        role: AllocationRole,
    ) -> Result<AllocationGroup> {
        let id = self.allocate(resource, GROUP_BYTES)?;
        self.write(id.offset + B_FLAGS, &[GROUP_CONTROL as u8])?;
        // Promotion changes the cached payload-write permission of this block.
        self.block_reads.get_mut().remove(&(resource, id));
        self.object_reads.get_mut().remove(&resource);
        self.u64(id.offset + BLOCK_HEADER, GROUP_MAGIC)?;
        self.u64(id.offset + BLOCK_HEADER + 8, role as u64)?;
        self.add(H_GROUPS, 1)?;
        Ok(AllocationGroup {
            resource,
            block: id,
        })
    }

    pub(super) fn allocate_in(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        len: u64,
    ) -> Result<BlockId> {
        self.allocate_backing_in(resource, group, len, &[], len, None)
    }

    // Public group allocations initialize the whole payload. Private pool slabs
    // use this internal path to initialize metadata only, then promote the block
    // before a slot is exposed. No partial payload enters public read admission.
    pub(super) fn allocate_backing_in(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        len: u64,
        prefix: &[u8],
        initialized_len: u64,
        refill_order: Option<u64>,
    ) -> Result<BlockId> {
        let mut descriptor = self.descriptor(resource, false)?;
        self.store
            .group_in_storage(resource, group, descriptor.storage)?;
        let order = allocation_order(len)?;
        let mut available = order;
        while available < GROUP_RETURN_ORDER
            && self.store.u64(Store::<M>::group_head(
                descriptor.storage,
                Some(group),
                available,
            ))? == 0
        {
            available += 1;
        }
        let offset = if available >= GROUP_RETURN_ORDER {
            // Tiny groups share arena pages. Only growing groups acquire larger
            // exclusive extents; no fixed 64 KiB (let alone 8 MiB) reservation.
            let target = if let Some(order) = refill_order {
                order
            } else {
                let reserved = self
                    .store
                    .u64(group.block.offset + BLOCK_HEADER + G_RESERVED)?;
                match reserved {
                    0..4096 => 2,       // 1 KiB
                    4096..32768 => 4,   // 4 KiB
                    32768..131072 => 6, // 16 KiB
                    _ => GROUP_RETURN_ORDER,
                }
            };
            available = order.max(target);
            let offset = self.take_free_chunk(descriptor.storage, available, None)?;
            let size = MIN_BLOCK << available;
            self.add(group.block.offset + BLOCK_HEADER + G_RESERVED, size)?;
            self.add(H_GROUP_RESERVED, size)?;
            // The refill is already detached from shared space. Split it
            // directly instead of publishing and removing a temporary group head.
            self.split_free_chunk(offset, order, available, Some(group))?
        } else {
            self.take_free_chunk_at(descriptor.storage, order, available, Some(group))?
        };
        let id = self.initialize_backing(
            resource,
            len,
            offset,
            order,
            Some(group),
            prefix,
            initialized_len,
        )?;
        self.link_allocation(resource, id, &mut descriptor)?;
        self.add(group.block.offset + BLOCK_HEADER + G_LIVE, 1)?;
        self.add(
            group.block.offset + BLOCK_HEADER + G_ALLOCATED,
            MIN_BLOCK << order,
        )?;
        Ok(id)
    }

    /// Return at most `budget` free buddy fragments to the shared allocator.
    /// Existing live blocks do not move. One fragment is at most one MiB.
    pub(super) fn trim_allocation_group(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        budget: usize,
        retired: bool,
    ) -> Result<usize> {
        let descriptor = self.descriptor(resource, retired)?;
        self.store
            .group_in_storage(resource, group, descriptor.storage)?;
        let mut done = 0;
        for _ in 0..budget {
            let Some((offset, order)) = (0..=MAX_ORDER)
                .rev()
                .find_map(|order| {
                    match self.store.u64(Store::<M>::group_head(
                        Storage::of_address(group.block.offset),
                        Some(group),
                        order,
                    )) {
                        Ok(0) => None,
                        value => Some(value.map(|offset| (offset, order))),
                    }
                })
                .transpose()?
            else {
                break;
            };
            self.free_remove_in(offset, order, Some(group))?;
            let size = MIN_BLOCK << order;
            self.sub(group.block.offset + BLOCK_HEADER + G_RESERVED, size)?;
            self.sub(H_GROUP_RESERVED, size)?;
            self.release_chunk(offset, order, None)?;
            done += 1;
        }
        Ok(done)
    }

    pub(super) fn release_group_allocation(&mut self, id: BlockId, block: &Block) -> Result<()> {
        let group = block
            .group
            .ok_or(Error::Corrupt("missing allocation group"))?;
        // free_member freshly admitted this exact live allocation. Its immutable
        // group link pins the control: supported control release rejects while
        // G_LIVE is nonzero, and public payload writes cannot change either header.
        self.sub(group.block.offset + BLOCK_HEADER + G_LIVE, 1)?;
        self.sub(
            group.block.offset + BLOCK_HEADER + G_ALLOCATED,
            MIN_BLOCK << block.order,
        )?;
        let (offset, order) = self.coalesce_chunk(id.offset, block.order, Some(group))?;
        // No older group fragment can reach this threshold: refills create only
        // smaller siblings and every large free result returns here immediately.
        // Publish this unlinked extent once, directly to its final destination.
        if order >= GROUP_RETURN_ORDER {
            let size = MIN_BLOCK << order;
            self.sub(group.block.offset + BLOCK_HEADER + G_RESERVED, size)?;
            self.sub(H_GROUP_RESERVED, size)?;
            self.release_chunk(offset, order, None)?;
        } else {
            self.free_push_in(offset, order, Some(group))?;
            // Private pools release whole 4 KiB slabs. Returning one largest
            // fragment after each released slab prevents sparse survivors from
            // accumulating spare group space across many old refill extents.
            // The available fragment is at least as large as this released slab,
            // so free group bytes cannot increase during pool shrinkage.
            if block.flags == POOL_SLAB
                || self.store.u64(group.block.offset + BLOCK_HEADER + G_LIVE)? == 0
            {
                self.trim_allocation_group(block.resource, group, 1, true)?;
            }
        }
        Ok(())
    }

    pub(super) fn group_control_ready(
        &mut self,
        resource: ResourceId,
        id: BlockId,
    ) -> Result<bool> {
        let group = AllocationGroup {
            resource,
            block: id,
        };
        self.store.group(resource, group)?;
        if self.store.u64(id.offset + BLOCK_HEADER + G_LIVE)? != 0 {
            return Err(Error::Busy);
        }
        if self.trim_allocation_group(resource, group, 1, true)? != 0 {
            return Ok(false);
        }
        if self.store.u64(id.offset + BLOCK_HEADER + G_RESERVED)? != 0
            || self.store.u64(id.offset + BLOCK_HEADER + G_ALLOCATED)? != 0
        {
            return Err(Error::Corrupt("allocation group accounting"));
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{HybridMemory, VecMemory};

    #[test]
    fn group_return_threshold_preserves_small_fragments_and_returns_large_results() -> Result<()> {
        for storage in [Storage::Retained, Storage::Stable] {
            let owner = OwnerId(931);
            let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new()))?;
            let (resource, group, mut blocks, other, sentinel) = store.write(owner, |write| {
                write.set_storage(storage)?;
                let resource = write.create(91, 3)?;
                let group = write.new_group(resource, AllocationRole::Payload)?;
                let other = write.create(92, 3)?;
                let sentinel = write.alloc_initialized(other, 64, &[0x6e; 64])?;
                let mut blocks = Vec::new();
                for _ in 0..8 {
                    let block = write.alloc_in(resource, group, (MIN_BLOCK << 7) - BLOCK_HEADER)?;
                    write.write_block(resource, block, 0, &[0xa5; 64])?;
                    blocks.push(block);
                }
                Ok((resource, group, blocks, other, sentinel))
            })?;
            let pair = blocks
                .iter()
                .enumerate()
                .find_map(|(i, block)| {
                    let arena = store.arena(block.offset).unwrap();
                    let buddy = arena.data + (arena.relative ^ (MIN_BLOCK << 7));
                    blocks
                        .iter()
                        .position(|other| other.offset == buddy)
                        .map(|j| (i, j))
                })
                .expect("eight half-threshold allocations contain a buddy pair");
            let left = blocks[pair.0];
            let right = blocks[pair.1];
            blocks.retain(|block| *block != left && *block != right);
            let reserved = store.stats()?.group_reserved_bytes;
            store.write(owner, |write| {
                let mut meta = write.meta(resource)?;
                meta.root = Some(left);
                write.set_meta(resource, meta)?;
                assert_eq!(
                    write.free_member(resource, group.block, false),
                    Err(Error::Busy)
                );
                write.free(resource, left)?;
                assert_eq!(write.meta(resource)?.root, None);
                assert_eq!(write.store.u64(H_GROUP_RESERVED)?, reserved);
                write.free(resource, right)?;
                assert_eq!(
                    write.store.u64(H_GROUP_RESERVED)?,
                    reserved - (MIN_BLOCK << 8)
                );
                for order in 8..=MAX_ORDER {
                    assert_eq!(
                        write.store.u64(
                            Store::<HybridMemory<VecMemory, VecMemory>>::group_head(
                                storage,
                                Some(group),
                                order
                            )
                        )?,
                        0
                    );
                }
                Ok(())
            })?;
            store = Store::open(store.into_memory())?;
            store.read(owner, |read| {
                assert_eq!(read.block_len(resource, left), Err(Error::StaleHandle));
                assert_eq!(read.block_len(resource, right), Err(Error::StaleHandle));
                let mut bytes = [0; 64];
                for block in &blocks {
                    read.read_block(resource, *block, 0, &mut bytes)?;
                    assert_eq!(bytes, [0xa5; 64]);
                }
                read.read_block(other, sentinel, 0, &mut bytes)?;
                assert_eq!(bytes, [0x6e; 64]);
                Ok(())
            })?;
            for order in [8, 9] {
                let before = store.stats()?.group_reserved_bytes;
                let len = (MIN_BLOCK << order) - BLOCK_HEADER;
                let block = store.write(owner, |write| write.alloc_in(resource, group, len))?;
                assert_eq!(
                    store.stats()?.group_reserved_bytes,
                    before + (MIN_BLOCK << order)
                );
                store.write(owner, |write| {
                    write.write_block(resource, block, 0, &vec![0xb6; len as usize])?;
                    write.free(resource, block)
                })?;
                assert_eq!(store.stats()?.group_reserved_bytes, before);
                let global = store.write(owner, |write| write.alloc(other, len))?;
                store.read(owner, |read| {
                    assert_eq!(read.block_len(resource, block), Err(Error::StaleHandle));
                    let mut bytes = vec![0xff; len as usize];
                    read.read_block(other, global, 0, &mut bytes)?;
                    assert!(bytes.iter().all(|byte| *byte == 0));
                    Ok(())
                })?;
                store.write(owner, |write| write.free(other, global))?;
            }
            store.write(owner, |write| write.retire(resource))?;
            while store.stats()?.retired_resources != 0 {
                assert_eq!(store.write(owner, |write| write.reclaim_step(1))?, 1);
                store = Store::open(store.into_memory())?;
            }
            assert_eq!(store.stats()?.allocation_groups, 0);
            assert_eq!(store.stats()?.group_reserved_bytes, 0);
            store.read(owner, |read| {
                let mut bytes = [0; 64];
                read.read_block(other, sentinel, 0, &mut bytes)?;
                assert_eq!(bytes, [0x6e; 64]);
                Ok(())
            })?;
        }
        Ok(())
    }
}
