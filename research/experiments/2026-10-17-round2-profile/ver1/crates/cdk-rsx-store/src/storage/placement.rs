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

impl<M: Memory> Store<M> {
    pub(super) fn group(&self, resource: ResourceId, group: AllocationGroup) -> Result<()> {
        let _profile_span = Span::enter(Phase::StoreGroupAdmission);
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
        let _profile_span = Span::enter(Phase::StoreGroupAdmission);
        self.check_identity(group.resource)?;
        if group.resource != resource {
            return Err(Error::WrongOwner);
        }
        let b = self.block_in_storage(resource, group.block, storage)?;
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
        let _profile_span = Span::enter(Phase::StoreGroupAllocate);
        let mut descriptor = self.descriptor(resource, false)?;
        self.store
            .group_in_storage(resource, group, descriptor.storage)?;
        let order = allocation_order(len)?;
        let mut available = order;
        while available <= MAX_ORDER
            && self.store.u64(Store::<M>::group_head(
                descriptor.storage,
                Some(group),
                available,
            ))? == 0
        {
            available += 1;
        }
        let offset = if available > MAX_ORDER {
            // Tiny groups share arena pages. Only growing groups acquire larger
            // exclusive extents; no fixed 64 KiB (let alone 8 MiB) reservation.
            let reserved = self
                .store
                .u64(group.block.offset + BLOCK_HEADER + G_RESERVED)?;
            let target = match reserved {
                0..4096 => 2,       // 1 KiB
                4096..32768 => 4,   // 4 KiB
                32768..131072 => 6, // 16 KiB
                _ => 8,             // 64 KiB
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
        let id = self.initialize_allocation(resource, len, offset, order, Some(group), &[])?;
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
        let _profile_span = Span::enter(Phase::StoreFree);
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
        self.store.group(block.resource, group)?;
        self.sub(group.block.offset + BLOCK_HEADER + G_LIVE, 1)?;
        self.sub(
            group.block.offset + BLOCK_HEADER + G_ALLOCATED,
            MIN_BLOCK << block.order,
        )?;
        self.release_chunk(id.offset, block.order, Some(group))?;
        // Large fully free regions immediately become available to other groups.
        // Smaller fragments remain useful for locality until explicitly trimmed
        // or the resource is reclaimed, one fragment per work unit.
        let mut released = false;
        for order in (8..=MAX_ORDER).rev() {
            let offset = self.store.u64(Store::<M>::group_head(
                Storage::of_address(group.block.offset),
                Some(group),
                order,
            ))?;
            if offset != 0 {
                self.free_remove_in(offset, order, Some(group))?;
                let size = MIN_BLOCK << order;
                self.sub(group.block.offset + BLOCK_HEADER + G_RESERVED, size)?;
                self.sub(H_GROUP_RESERVED, size)?;
                self.release_chunk(offset, order, None)?;
                released = true;
                break;
            }
        }
        if !released && self.store.u64(group.block.offset + BLOCK_HEADER + G_LIVE)? == 0 {
            self.trim_allocation_group(block.resource, group, 1, true)?;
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
