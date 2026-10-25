//! Explicit resumable conversion. Converters are trusted owner maintenance code:
//! the store freezes `Module::update`, not arbitrary raw StoreWrite capability.
use super::*;
use crate::storage::{AllocationGroup, AllocationRole, PrivatePoolRefill};
use crate::{BlockId, ResourceMeta};
use std::collections::{BTreeMap, BTreeSet};

mod atomic;
#[cfg(test)]
mod birth_tests;
#[cfg(all(test, feature = "derive"))]
mod disposal_tests;

const JOB_KIND: u32 = 41;
const JOB_SCHEMA: u64 = 0x4d49475241544533;
const JOB_HEADER: usize = 240;
const MAX_CURSOR: usize = 1024;
const JOB_SIZE: usize = JOB_HEADER + MAX_CURSOR;
const ENTRY_SIZE: u64 = 40;
const TARGET: u64 = 1;
const SOURCE: u64 = 2;
const SOURCE_DISPOSE: u64 = 3;

fn check_versions<S: MemoryContract, T: MemoryContract>() -> Result<()> {
    const {
        let _ = S::OBJECT_CONTRACT;
        let _ = T::OBJECT_CONTRACT;
        let () = S::VALIDATE;
        let () = T::VALIDATE;
        assert!(S::VERSION > 0, "migration source version must be positive");
        assert!(
            T::VERSION > S::VERSION,
            "migration target version must advance"
        );
    }
    Ok(())
}

/// A frozen converter/parameter fingerprint supplied by the host. Use a content
/// digest of converter revision, source/target schemas and saved configuration.
/// The store compares all 32 bytes; it cannot prove that a binary's code agrees.
pub type PlanId = [u8; 32];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MigrationPhase {
    Copying,
    Validating,
    Ready,
    Cleanup,
    Aborting,
    Complete,
}
impl MigrationPhase {
    fn code(self) -> u64 {
        match self {
            Self::Copying => 1,
            Self::Validating => 2,
            Self::Ready => 3,
            Self::Cleanup => 4,
            Self::Aborting => 5,
            Self::Complete => 6,
        }
    }
    fn decode(n: u64) -> Result<Self> {
        match n {
            1 => Ok(Self::Copying),
            2 => Ok(Self::Validating),
            3 => Ok(Self::Ready),
            4 => Ok(Self::Cleanup),
            5 => Ok(Self::Aborting),
            6 => Ok(Self::Complete),
            _ => Err(Error::Corrupt("migration phase")),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Continue,
    Done,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrationProgress {
    pub phase: MigrationPhase,
    pub cursor: Vec<u8>,
    pub items: u64,
    pub bytes: u64,
    pub pending_cleanup: u64,
}

/// Cooperative work allowance. Charge before each bounded record/chunk. This
/// bounds admitted item/byte work, not arbitrary computation inside a converter.
#[derive(Clone, Copy, Debug)]
pub struct WorkBudget {
    items: u32,
    bytes: u64,
    used_items: u32,
    used_bytes: u64,
}
impl WorkBudget {
    pub fn new(items: u32, bytes: u64) -> Self {
        Self {
            items,
            bytes,
            used_items: 0,
            used_bytes: 0,
        }
    }
    pub fn charge(&mut self, bytes: u64) -> Result<()> {
        if self.items == 0 || bytes > self.bytes {
            return Err(Error::BudgetExceeded);
        }
        self.items -= 1;
        self.bytes -= bytes;
        self.used_items += 1;
        self.used_bytes += bytes;
        Ok(())
    }
    pub fn remaining_items(&self) -> u32 {
        self.items
    }
    pub fn remaining_bytes(&self) -> u64 {
        self.bytes
    }
}

/// Write adapter records each newly created resource for preactivation abort.
/// Existing resources may be adopted by retaining their exact handles in the
/// target root. Do not mutate the frozen source graph through this capability.
pub struct MigrationWrite<'a, W: StoreWrite> {
    inner: &'a mut W,
    created: Vec<ResourceId>,
    superseded: Vec<(ResourceId, u64)>,
}
impl<W: StoreWrite> MigrationWrite<'_, W> {
    /// Explicitly identify a source resource no target or external alias needs.
    /// This is a retirement intention, not immediate deletion. If still pinned,
    /// cleanup waits; it never forcibly frees the resource.
    pub fn retire_after_cutover(&mut self, id: ResourceId) -> Result<()> {
        self.inner.meta(id)?;
        self.superseded.push((id, SOURCE));
        Ok(())
    }

    /// Dispose an obsolete subtree after activation. A pinned root remains
    /// usable until its last alias is removed; its disposal intent is durable.
    /// Descendants adopted by the target or held by another live alias survive.
    pub fn dispose_after_cutover(&mut self, id: ResourceId) -> Result<()> {
        self.inner.meta(id)?;
        self.superseded.push((id, SOURCE_DISPOSE));
        Ok(())
    }
}
impl<W: StoreWrite> StoreRead for MigrationWrite<'_, W> {
    unsafe fn read_private_block(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        // SAFETY: this adapter preserves the caller's private-link invariant.
        unsafe {
            self.inner
                .read_private_block(resource, address, offset, out)
        }
    }
    unsafe fn with_private_bytes(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        // SAFETY: no mutation or view outlives this forwarding call.
        unsafe {
            self.inner
                .with_private_bytes(resource, address, offset, len, f)
        }
    }
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: crate::storage::ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner
            .with_object_bytes(resource, layout, offset, len, f)
    }

    fn store_id(&self) -> StoreId {
        self.inner.store_id()
    }
    fn owner(&self) -> OwnerId {
        self.inner.owner()
    }
    fn storage(&self, id: ResourceId) -> Result<Storage> {
        self.inner.storage(id)
    }
    fn reference_depth(&self, id: ResourceId) -> Result<Option<u32>> {
        self.inner.reference_depth(id)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.inner.meta(id)
    }
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.inner.read_block(resource, block, offset, out)
    }
    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        self.inner.block_len(resource, block)
    }
    fn with_bounded_block_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        minimum: u64,
        maximum: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner
            .with_bounded_block_bytes(resource, block, minimum, maximum, f)
    }
    fn with_read_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner.with_read_bytes(resource, block, range, f)
    }
    fn inbound_refs(&self, id: ResourceId) -> Result<u64> {
        self.inner.inbound_refs(id)
    }
}
impl<W: StoreWrite> StoreWrite for MigrationWrite<'_, W> {
    fn alloc_private(&mut self, resource: ResourceId, len: u64, prefix: &[u8]) -> Result<u64> {
        self.inner.alloc_private(resource, len, prefix)
    }
    fn alloc_private_with_refill(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
        refill: PrivatePoolRefill,
    ) -> Result<u64> {
        self.inner.alloc_private_with_refill(resource, len, prefix, refill)
    }
    unsafe fn free_private_slot(&mut self, resource: ResourceId, offset: u64) -> Result<()> {
        // SAFETY: ownership restrictions and the caller's link invariant survive forwarding.
        unsafe { self.inner.free_private_slot(resource, offset) }
    }
    unsafe fn free_private_slots(&mut self, resource: ResourceId, addresses: &[u64]) -> Result<()> {
        // SAFETY: the caller's live-slot and reference proofs survive forwarding.
        unsafe { self.inner.free_private_slots(resource, addresses) }
    }
    unsafe fn write_private_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[crate::storage::PrivateWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        // SAFETY: ownership restrictions and the caller's link invariant survive forwarding.
        unsafe { self.inner.write_private_blocks(resource, writes, meta) }
    }
    fn write_object_bytes(
        &mut self,
        resource: ResourceId,
        layout: crate::storage::ObjectType,
        offset: usize,
        data: &[u8],
    ) -> Result<()> {
        self.inner
            .write_object_bytes(resource, layout, offset, data)
    }

    fn fresh_token(&mut self) -> Result<u64> {
        self.inner.fresh_token()
    }
    fn current_storage(&self) -> Storage {
        self.inner.current_storage()
    }
    fn set_storage(&mut self, storage: Storage) -> Result<Storage> {
        self.inner.set_storage(storage)
    }
    fn create(&mut self, kind: u32, schema: u64) -> Result<ResourceId> {
        let id = self.inner.create(kind, schema)?;
        self.created.push(id);
        Ok(id)
    }
    fn create_ranked(&mut self, kind: u32, schema: u64, depth: u32) -> Result<ResourceId> {
        let id = self.inner.create_ranked(kind, schema, depth)?;
        self.created.push(id);
        Ok(id)
    }
    fn set_meta(&mut self, id: ResourceId, meta: ResourceMeta) -> Result<()> {
        self.inner.set_meta(id, meta)
    }
    fn alloc(&mut self, id: ResourceId, len: u64) -> Result<BlockId> {
        self.inner.alloc(id, len)
    }
    fn alloc_initialized(
        &mut self,
        resource: ResourceId,
        len: u64,
        data: &[u8],
    ) -> Result<BlockId> {
        self.inner.alloc_initialized(resource, len, data)
    }
    fn write_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[crate::storage::BlockWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        self.inner.write_blocks(resource, writes, meta)
    }
    fn new_group(&mut self, id: ResourceId, role: AllocationRole) -> Result<AllocationGroup> {
        self.inner.new_group(id, role)
    }
    fn alloc_in(&mut self, id: ResourceId, group: AllocationGroup, len: u64) -> Result<BlockId> {
        self.inner.alloc_in(id, group, len)
    }
    fn trim_group(
        &mut self,
        id: ResourceId,
        group: AllocationGroup,
        budget: usize,
    ) -> Result<usize> {
        self.inner.trim_group(id, group, budget)
    }
    fn write_block(
        &mut self,
        id: ResourceId,
        block: BlockId,
        offset: u64,
        bytes: &[u8],
    ) -> Result<()> {
        self.inner.write_block(id, block, offset, bytes)
    }
    fn free(&mut self, id: ResourceId, block: BlockId) -> Result<()> {
        self.inner.free(id, block)
    }
    fn retire(&mut self, id: ResourceId) -> Result<()> {
        self.inner.retire(id)
    }
    fn dispose(&mut self, id: ResourceId) -> Result<()> {
        self.inner.dispose(id)
    }
    fn reclaim_step(&mut self, budget: usize) -> Result<usize> {
        self.inner.reclaim_step(budget)
    }
    fn retain(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        self.inner.retain(from, to)
    }
    fn release(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        self.inner.release(from, to)
    }
    fn abort(&mut self, error: Error) -> ! {
        self.inner.abort(error)
    }
}

/// Constructor-only capability used by the convenient upgrade API. Reading and
/// adopting frozen handles is allowed, while mutation authority is restricted
/// to resources created during this constructor invocation. The underlying
/// migration adapter records every birth for abort cleanup.
pub(crate) struct BirthWrite<'a> {
    inner: &'a mut dyn StoreWrite,
    created: BTreeSet<ResourceId>,
    outgoing: BTreeMap<ResourceId, BTreeMap<ResourceId, u64>>,
}

impl<'a> BirthWrite<'a> {
    pub(crate) fn new(inner: &'a mut dyn StoreWrite) -> Self {
        Self {
            inner,
            created: BTreeSet::new(),
            outgoing: BTreeMap::new(),
        }
    }

    /// Check that the constructor returned every new live resource, directly
    /// or through another new resource. Following only this local graph avoids
    /// scanning the adopted frozen source graph.
    pub(crate) fn validate_result(&mut self, value: &impl crate::Codec) -> Result<()> {
        let mut pending = Vec::new();
        value.visit_references(&mut |resource| pending.push(resource));
        let mut reachable = BTreeSet::new();
        while let Some(resource) = pending.pop() {
            if !self.created.contains(&resource) || !reachable.insert(resource) {
                continue;
            }
            if let Some(children) = self.outgoing.get(&resource) {
                pending.extend(children.keys().copied());
            }
        }
        if reachable.len() != self.created.len() {
            return self.reject("upgrade constructor discarded a new resource");
        }
        Ok(())
    }

    pub(crate) fn reference_graph(&self) -> BTreeMap<ResourceId, BTreeSet<ResourceId>> {
        self.created
            .iter()
            .map(|&resource| {
                let children = self
                    .outgoing
                    .get(&resource)
                    .map(|children| children.keys().copied().collect())
                    .unwrap_or_default();
                (resource, children)
            })
            .collect()
    }

    fn require_birth(&mut self, resource: ResourceId) -> Result<()> {
        if self.created.contains(&resource) {
            Ok(())
        } else {
            self.reject("upgrade constructor cannot mutate existing resources")
        }
    }

    fn reject<T>(&mut self, message: &'static str) -> Result<T> {
        let error = Error::InvalidInput(message);
        self.inner.abort(error)
    }
}

impl StoreRead for BirthWrite<'_> {
    unsafe fn read_private_block(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        // SAFETY: this adapter preserves the caller's private-link invariant.
        unsafe {
            self.inner
                .read_private_block(resource, address, offset, out)
        }
    }
    unsafe fn with_private_bytes(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        // SAFETY: no mutation or view outlives this forwarding call.
        unsafe {
            self.inner
                .with_private_bytes(resource, address, offset, len, f)
        }
    }
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: crate::storage::ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner
            .with_object_bytes(resource, layout, offset, len, f)
    }

    fn store_id(&self) -> StoreId {
        self.inner.store_id()
    }
    fn owner(&self) -> OwnerId {
        self.inner.owner()
    }
    fn storage(&self, id: ResourceId) -> Result<Storage> {
        self.inner.storage(id)
    }
    fn reference_depth(&self, id: ResourceId) -> Result<Option<u32>> {
        self.inner.reference_depth(id)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.inner.meta(id)
    }
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.inner.read_block(resource, block, offset, out)
    }
    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        self.inner.block_len(resource, block)
    }
    fn with_bounded_block_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        minimum: u64,
        maximum: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner
            .with_bounded_block_bytes(resource, block, minimum, maximum, f)
    }
    fn with_read_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner.with_read_bytes(resource, block, range, f)
    }
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64> {
        self.inner.inbound_refs(resource)
    }
}

impl StoreWrite for BirthWrite<'_> {
    fn alloc_private(&mut self, resource: ResourceId, len: u64, prefix: &[u8]) -> Result<u64> {
        self.require_birth(resource)?;
        self.inner.alloc_private(resource, len, prefix)
    }
    fn alloc_private_with_refill(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
        refill: PrivatePoolRefill,
    ) -> Result<u64> {
        self.require_birth(resource)?;
        self.inner.alloc_private_with_refill(resource, len, prefix, refill)
    }
    unsafe fn free_private_slot(&mut self, resource: ResourceId, offset: u64) -> Result<()> {
        self.require_birth(resource)?;
        // SAFETY: ownership restrictions and the caller's link invariant survive forwarding.
        unsafe { self.inner.free_private_slot(resource, offset) }
    }
    unsafe fn free_private_slots(&mut self, resource: ResourceId, addresses: &[u64]) -> Result<()> {
        self.require_birth(resource)?;
        // SAFETY: the caller's live-slot and reference proofs survive forwarding.
        unsafe { self.inner.free_private_slots(resource, addresses) }
    }
    unsafe fn write_private_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[crate::storage::PrivateWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        self.require_birth(resource)?;
        // SAFETY: ownership restrictions and the caller's link invariant survive forwarding.
        unsafe { self.inner.write_private_blocks(resource, writes, meta) }
    }
    fn write_object_bytes(
        &mut self,
        resource: ResourceId,
        layout: crate::storage::ObjectType,
        offset: usize,
        data: &[u8],
    ) -> Result<()> {
        self.require_birth(resource)?;
        self.inner
            .write_object_bytes(resource, layout, offset, data)
    }

    fn fresh_token(&mut self) -> Result<u64> {
        self.inner.fresh_token()
    }
    fn current_storage(&self) -> Storage {
        self.inner.current_storage()
    }
    fn set_storage(&mut self, storage: Storage) -> Result<Storage> {
        self.inner.set_storage(storage)
    }
    fn create(&mut self, kind: u32, schema: u64) -> Result<ResourceId> {
        let resource = self.inner.create(kind, schema)?;
        self.created.insert(resource);
        Ok(resource)
    }
    fn create_ranked(&mut self, kind: u32, schema: u64, depth: u32) -> Result<ResourceId> {
        let resource = self.inner.create_ranked(kind, schema, depth)?;
        self.created.insert(resource);
        Ok(resource)
    }
    fn set_meta(&mut self, resource: ResourceId, meta: ResourceMeta) -> Result<()> {
        self.require_birth(resource)?;
        self.inner.set_meta(resource, meta)
    }
    fn alloc(&mut self, resource: ResourceId, len: u64) -> Result<BlockId> {
        self.require_birth(resource)?;
        self.inner.alloc(resource, len)
    }
    fn alloc_initialized(
        &mut self,
        resource: ResourceId,
        len: u64,
        data: &[u8],
    ) -> Result<BlockId> {
        self.require_birth(resource)?;
        self.inner.alloc_initialized(resource, len, data)
    }
    fn write_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[crate::storage::BlockWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        self.require_birth(resource)?;
        self.inner.write_blocks(resource, writes, meta)
    }
    fn new_group(&mut self, resource: ResourceId, role: AllocationRole) -> Result<AllocationGroup> {
        self.require_birth(resource)?;
        self.inner.new_group(resource, role)
    }
    fn alloc_in(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        len: u64,
    ) -> Result<BlockId> {
        self.require_birth(resource)?;
        self.inner.alloc_in(resource, group, len)
    }
    fn trim_group(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        budget: usize,
    ) -> Result<usize> {
        self.require_birth(resource)?;
        self.inner.trim_group(resource, group, budget)
    }
    fn write_block(
        &mut self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        data: &[u8],
    ) -> Result<()> {
        self.require_birth(resource)?;
        self.inner.write_block(resource, block, offset, data)
    }
    fn free(&mut self, resource: ResourceId, block: BlockId) -> Result<()> {
        self.require_birth(resource)?;
        self.inner.free(resource, block)
    }
    fn retire(&mut self, resource: ResourceId) -> Result<()> {
        self.require_birth(resource)?;
        self.inner.retire(resource)?;
        self.created.remove(&resource);
        self.outgoing.remove(&resource);
        Ok(())
    }
    fn dispose(&mut self, resource: ResourceId) -> Result<()> {
        self.require_birth(resource)?;
        // Recursive disposal can affect preexisting descendants adopted by a
        // new resource, so constructors cannot initiate it at all.
        self.reject("upgrade constructor cannot dispose resources")
    }
    fn reclaim_step(&mut self, _budget: usize) -> Result<usize> {
        self.reject("upgrade constructor cannot reclaim resources")
    }
    fn retain(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        self.require_birth(from)?;
        let previous = self
            .outgoing
            .get(&from)
            .and_then(|children| children.get(&to))
            .copied()
            .unwrap_or(0);
        let Some(next) = previous.checked_add(1) else {
            self.inner.abort(Error::Overflow);
        };
        self.inner.retain(from, to)?;
        self.outgoing.entry(from).or_default().insert(to, next);
        Ok(())
    }
    fn release(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        self.require_birth(from)?;
        self.inner.release(from, to)?;
        let children = self
            .outgoing
            .get_mut(&from)
            .expect("successful release has a recorded retaining source");
        let count = children
            .get_mut(&to)
            .expect("successful release has a recorded retaining target");
        *count -= 1;
        if *count == 0 {
            children.remove(&to);
        }
        Ok(())
    }
    fn abort(&mut self, error: Error) -> ! {
        self.inner.abort(error)
    }
}

#[derive(Clone)]
struct Job {
    plan: PlanId,
    phase: MigrationPhase,
    source: ResourceId,
    target: ResourceId,
    source_contract: crate::codec::ContractId,
    target_contract: crate::codec::ContractId,
    source_schema: u64,
    target_schema: u64,
    source_version: u32,
    target_version: u32,
    generation: u64,
    cursor: Vec<u8>,
    items: u64,
    bytes: u64,
    head: Option<BlockId>,
    tail: Option<BlockId>,
    pending: u64,
}
fn read_block_id(b: &[u8], at: usize) -> Option<BlockId> {
    let offset = u64_at(b, at);
    (offset != 0).then(|| BlockId {
        offset,
        incarnation: u64_at(b, at + 8),
    })
}
fn write_block_id(b: &mut [u8], at: usize, id: Option<BlockId>) {
    set64(b, at, id.map_or(0, |v| v.offset));
    set64(b, at + 8, id.map_or(0, |v| v.incarnation));
}
impl Job {
    fn load(store: &impl StoreRead, id: ResourceId) -> Result<Self> {
        let meta = store.meta(id)?;
        if meta.kind != JOB_KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != JOB_SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        if meta.len != JOB_SIZE as u64 {
            return Err(Error::Corrupt("migration job size"));
        }
        let mut b = [0; JOB_SIZE];
        store.read_block(
            id,
            meta.root.ok_or(Error::Corrupt("migration root"))?,
            0,
            &mut b,
        )?;
        let len =
            usize::try_from(u64_at(&b, 168)).map_err(|_| Error::Corrupt("migration cursor"))?;
        if len > MAX_CURSOR {
            return Err(Error::Corrupt("migration cursor bound"));
        }
        let job = Self {
            plan: b[..32].try_into().unwrap(),
            phase: MigrationPhase::decode(u64_at(&b, 32))?,
            source: get_id(&b, 40, store.store_id()),
            target: get_id(&b, 56, store.store_id()),
            source_contract: b[176..208].try_into().unwrap(),
            target_contract: b[208..240].try_into().unwrap(),
            source_schema: u64_at(&b, 72),
            target_schema: u64_at(&b, 80),
            source_version: u32::try_from(u64_at(&b, 88))
                .map_err(|_| Error::Corrupt("source version"))?,
            target_version: u32::try_from(u64_at(&b, 96))
                .map_err(|_| Error::Corrupt("target version"))?,
            generation: u64_at(&b, 104),
            items: u64_at(&b, 112),
            bytes: u64_at(&b, 120),
            head: read_block_id(&b, 128),
            tail: read_block_id(&b, 144),
            pending: u64_at(&b, 160),
            cursor: b[JOB_HEADER..JOB_HEADER + len].to_vec(),
        };
        if job.head.is_none() != job.tail.is_none() || job.head.is_none() != (job.pending == 0) {
            return Err(Error::Corrupt("migration ledger"));
        }
        Ok(job)
    }
    fn save(&self, store: &mut impl StoreWrite, id: ResourceId) -> Result<()> {
        if self.cursor.len() > MAX_CURSOR {
            return Err(Error::InvalidInput("migration cursor exceeds 1024 bytes"));
        }
        let mut meta = store.meta(id)?;
        let root = match meta.root {
            Some(block) => block,
            None => store.alloc(id, JOB_SIZE as u64)?,
        };
        let mut b = [0; JOB_SIZE];
        b[..32].copy_from_slice(&self.plan);
        b[176..208].copy_from_slice(&self.source_contract);
        b[208..240].copy_from_slice(&self.target_contract);
        set64(&mut b, 32, self.phase.code());
        put_id(&mut b, 40, self.source);
        put_id(&mut b, 56, self.target);
        for (at, value) in [
            (72, self.source_schema),
            (80, self.target_schema),
            (88, u64::from(self.source_version)),
            (96, u64::from(self.target_version)),
            (104, self.generation),
            (112, self.items),
            (120, self.bytes),
            (160, self.pending),
            (168, self.cursor.len() as u64),
        ] {
            set64(&mut b, at, value);
        }
        write_block_id(&mut b, 128, self.head);
        write_block_id(&mut b, 144, self.tail);
        b[JOB_HEADER..JOB_HEADER + self.cursor.len()].copy_from_slice(&self.cursor);
        store.write_block(id, root, 0, &b)?;
        meta.root = Some(root);
        meta.len = JOB_SIZE as u64;
        store.set_meta(id, meta)
    }
    fn check<S: MemoryContract, T: MemoryContract>(&self, plan: PlanId) -> Result<()> {
        if self.plan != plan {
            return Err(Error::InvalidInput("migration plan identity differs"));
        }
        check_versions::<S, T>()?;
        if self.source_schema != S::SCHEMA
            || self.target_schema != T::SCHEMA
            || self.source_contract != S::OBJECT_CONTRACT
            || self.target_contract != T::OBJECT_CONTRACT
            || self.source_version != S::VERSION
            || self.target_version != T::VERSION
        {
            return Err(Error::SchemaMismatch);
        }
        Ok(())
    }
    fn check_catalog<S: MemoryContract, T: MemoryContract>(&self, catalog: &Catalog) -> Result<()> {
        let (active, generation, frozen) = match self.phase {
            MigrationPhase::Copying
            | MigrationPhase::Validating
            | MigrationPhase::Ready
            | MigrationPhase::Aborting => {
                catalog.check::<S>(Some(self.generation))?;
                (self.source, self.generation, true)
            }
            MigrationPhase::Cleanup => {
                let generation = self.generation.checked_add(1).ok_or(Error::Overflow)?;
                catalog.check::<T>(Some(generation))?;
                (self.target, generation, false)
            }
            MigrationPhase::Complete => return Err(Error::Corrupt("persisted complete migration")),
        };
        if catalog.active != active || catalog.generation != generation || catalog.frozen != frozen
        {
            return Err(Error::Corrupt("migration catalog phase"));
        }
        Ok(())
    }
    fn progress(&self) -> MigrationProgress {
        MigrationProgress {
            phase: self.phase,
            cursor: self.cursor.clone(),
            items: self.items,
            bytes: self.bytes,
            pending_cleanup: self.pending,
        }
    }
    fn record(
        &mut self,
        store: &mut impl StoreWrite,
        job: ResourceId,
        kind: u64,
        resource: ResourceId,
    ) -> Result<()> {
        let block = store.alloc(job, ENTRY_SIZE)?;
        let mut b = [0; ENTRY_SIZE as usize];
        set64(&mut b, 0, kind);
        put_id(&mut b, 8, resource);
        write_block_id(&mut b, 24, self.head);
        store.write_block(job, block, 0, &b)?;
        if self.head.is_none() {
            self.tail = Some(block);
        }
        self.head = Some(block);
        self.pending = self.pending.checked_add(1).ok_or(Error::Overflow)?;
        Ok(())
    }
    fn capture<W: StoreWrite>(
        &mut self,
        write: &mut MigrationWrite<'_, W>,
        job: ResourceId,
    ) -> Result<()> {
        for resource in core::mem::take(&mut write.created) {
            match write.inner.meta(resource) {
                Ok(_) => {
                    write.inner.retain(job, resource)?;
                    self.record(write.inner, job, TARGET, resource)?;
                }
                Err(Error::Retired | Error::StaleHandle) => {}
                Err(error) => return Err(error),
            }
        }
        for (resource, kind) in core::mem::take(&mut write.superseded) {
            self.record(write.inner, job, kind, resource)?;
        }
        Ok(())
    }
}

/// A durable conversion binding. Reopen it with the same frozen source, target
/// and plan after every process/canister upgrade; cursors are read from memory.
/// The target revision must advance; this is checked when compiling a concrete
/// conversion, including conversions that leave the representation unchanged.
///
/// ```compile_fail
/// use cdk_rsx_store::{Store, Persistent, VecMemory};
/// use cdk_rsx_store::module::{Migration, Module};
/// #[derive(Persistent)]
/// struct Memory { count: u64 }
/// impl cdk_rsx_store::MemoryContract for Memory { const VERSION: u32 = 1; }
/// let mut store = Store::format(VecMemory::new()).unwrap();
/// let root = Module::create(&mut store, |_| Ok(Memory { count: 1 })).unwrap();
/// let _ = Migration::<Memory, Memory>::begin(&root, &mut store, [1; 32], |_, old| {
///     Ok(Memory { count: old.count })
/// });
/// ```
pub struct Migration<S: MemoryContract, T: MemoryContract> {
    owner: OwnerId,
    catalog: ResourceId,
    job: ResourceId,
    plan: PlanId,
    marker: PhantomData<fn() -> (S, T)>,
}
impl<S: MemoryContract, T: MemoryContract> Migration<S, T> {
    /// The host must establish its own eligibility/drain condition before this
    /// call. Begin freezes only this module's ordinary update entry point.
    pub fn begin<M: Memory>(
        source: &Module<S>,
        store: &mut Store<M>,
        plan: PlanId,
        init: impl FnOnce(&mut MigrationWrite<'_, Write<'_, M>>, &S) -> Result<T>,
    ) -> Result<Self> {
        Self::begin_with_cursor(source, store, plan, |write, source| {
            Ok((init(write, source)?, Vec::new()))
        })
    }
    pub(super) fn begin_with_cursor<M: Memory>(
        source: &Module<S>,
        store: &mut Store<M>,
        plan: PlanId,
        init: impl FnOnce(&mut MigrationWrite<'_, Write<'_, M>>, &S) -> Result<(T, Vec<u8>)>,
    ) -> Result<Self> {
        source.check_store(store)?;
        check_versions::<S, T>()?;
        let job = store.write(source.owner, |write| {
            let mut catalog = Catalog::load(write, source.catalog)?;
            catalog.check::<S>(Some(source.generation))?;
            if catalog.job.is_some() || catalog.frozen {
                return Err(Error::Busy);
            }
            write.with_storage(write.storage(catalog.active)?, |write| {
                let old_root = Object::<S>::from_resource(catalog.active).get(write)?;
                let job_id = write.create(JOB_KIND, JOB_SCHEMA)?;
                let mut tracked = MigrationWrite {
                    inner: write,
                    created: Vec::new(),
                    superseded: Vec::new(),
                };
                let (target, cursor) = init(&mut tracked, &old_root)?;
                let target = Object::new(&mut tracked, target)?;
                let mut job = Job {
                    plan,
                    phase: MigrationPhase::Copying,
                    source: catalog.active,
                    target: target.resource(),
                    source_contract: S::OBJECT_CONTRACT,
                    target_contract: T::OBJECT_CONTRACT,
                    source_schema: S::SCHEMA,
                    target_schema: T::SCHEMA,
                    source_version: S::VERSION,
                    target_version: T::VERSION,
                    generation: source.generation,
                    cursor,
                    items: 0,
                    bytes: 0,
                    head: None,
                    tail: None,
                    pending: 0,
                };
                job.capture(&mut tracked, job_id)?;
                job.record(tracked.inner, job_id, SOURCE_DISPOSE, catalog.active)?;
                tracked.inner.retain(job_id, job.source)?;
                tracked.inner.retain(job_id, job.target)?;
                tracked.inner.retain(source.catalog, job_id)?;
                job.save(tracked.inner, job_id)?;
                catalog.job = Some(job_id);
                catalog.frozen = true;
                catalog.save(tracked.inner, source.catalog)?;
                Ok(job_id)
            })
        })?;
        Ok(Self {
            owner: source.owner,
            catalog: source.catalog,
            job,
            plan,
            marker: PhantomData,
        })
    }
    pub fn open<M: Memory>(store: &Store<M>, plan: PlanId) -> Result<Self> {
        Self::open_named(store, "", plan)
    }
    pub fn open_named<M: Memory>(store: &Store<M>, instance: &str, plan: PlanId) -> Result<Self> {
        check_versions::<S, T>()?;
        let owner = module_owner(instance)?;
        let catalog = store
            .find_resource(owner, CATALOG_KIND, CATALOG_SCHEMA)?
            .ok_or(Error::NotFound)?;
        let job = store.read(owner, |read| {
            let saved = Catalog::load(read, catalog)?;
            saved.check_identity(read, catalog, instance)?;
            let id = saved.job.ok_or(Error::NotFound)?;
            let job = Job::load(read, id)?;
            job.check::<S, T>(plan)?;
            job.check_catalog::<S, T>(&saved)?;
            Ok(id)
        })?;
        Ok(Self {
            owner,
            catalog,
            job,
            plan,
            marker: PhantomData,
        })
    }
    /// Low-level owner capability for bounded post-migration reclamation.
    pub fn owner(&self) -> OwnerId {
        self.owner
    }
    fn check_store<M: Memory>(&self, store: &Store<M>) -> Result<()> {
        if self.catalog.store_id() != store.store_id() {
            Err(Error::WrongStore)
        } else {
            Ok(())
        }
    }
    fn load(&self, store: &impl StoreRead) -> Result<(Catalog, Job)> {
        let catalog = Catalog::load(store, self.catalog)?;
        if catalog.job != Some(self.job) {
            return Err(Error::StaleHandle);
        }
        let job = Job::load(store, self.job)?;
        job.check::<S, T>(self.plan)?;
        job.check_catalog::<S, T>(&catalog)?;
        Ok((catalog, job))
    }
    pub fn progress<M: Memory>(&self, store: &Store<M>) -> Result<MigrationProgress> {
        self.check_store(store)?;
        store.read(self.owner, |read| Ok(self.load(read)?.1.progress()))
    }
    /// One atomic copy batch. `cursor` is at most 1024 bytes. Charge the supplied
    /// budget before each bounded unit and return Continue before exhaustion.
    pub fn step<M: Memory>(
        &self,
        store: &mut Store<M>,
        mut budget: WorkBudget,
        f: impl FnOnce(
            &mut MigrationWrite<'_, Write<'_, M>>,
            &S,
            &mut T,
            &mut Vec<u8>,
            &mut WorkBudget,
        ) -> Result<Step>,
    ) -> Result<MigrationProgress> {
        self.check_store(store)?;
        store.write(self.owner, |write| {
            let (_, mut job) = self.load(write)?;
            if job.phase != MigrationPhase::Copying {
                return Err(Error::Busy);
            }
            write.with_storage(write.storage(job.target)?, |write| {
                let source = Object::<S>::from_resource(job.source).get(write)?;
                let object = Object::<T>::from_resource(job.target);
                let mut target = object.get(write)?;
                let mut tracked = MigrationWrite {
                    inner: write,
                    created: Vec::new(),
                    superseded: Vec::new(),
                };
                let step = f(
                    &mut tracked,
                    &source,
                    &mut target,
                    &mut job.cursor,
                    &mut budget,
                )?;
                if budget.used_items == 0 && step == Step::Continue {
                    return Err(Error::InvalidInput(
                        "migration batch made no charged progress",
                    ));
                }
                object.set(&mut tracked, target)?;
                job.capture(&mut tracked, self.job)?;
                job.items = job
                    .items
                    .checked_add(u64::from(budget.used_items))
                    .ok_or(Error::Overflow)?;
                job.bytes = job
                    .bytes
                    .checked_add(budget.used_bytes)
                    .ok_or(Error::Overflow)?;
                if step == Step::Done {
                    job.phase = MigrationPhase::Validating;
                    job.cursor.clear();
                }
                job.save(tracked.inner, self.job)?;
                Ok(job.progress())
            })
        })
    }
    /// Explicit bounded validation. The closure receives a read capability;
    /// only validation cursor/progress metadata changes in this write scope.
    pub fn validate_step<M: Memory>(
        &self,
        store: &mut Store<M>,
        mut budget: WorkBudget,
        f: impl FnOnce(&dyn StoreRead, &S, &T, &mut Vec<u8>, &mut WorkBudget) -> Result<Step>,
    ) -> Result<MigrationProgress> {
        self.check_store(store)?;
        store.write(self.owner, |write| {
            let (_, mut job) = self.load(write)?;
            if job.phase != MigrationPhase::Validating {
                return Err(Error::Busy);
            }
            let source = Object::<S>::from_resource(job.source).get(write)?;
            let target = Object::<T>::from_resource(job.target).get(write)?;
            let step = f(write, &source, &target, &mut job.cursor, &mut budget)?;
            if budget.used_items == 0 && step == Step::Continue {
                return Err(Error::InvalidInput(
                    "validation batch made no charged progress",
                ));
            }
            job.items = job
                .items
                .checked_add(u64::from(budget.used_items))
                .ok_or(Error::Overflow)?;
            job.bytes = job
                .bytes
                .checked_add(budget.used_bytes)
                .ok_or(Error::Overflow)?;
            if step == Step::Done {
                job.phase = MigrationPhase::Ready;
                job.cursor.clear();
            }
            job.save(write, self.job)?;
            Ok(job.progress())
        })
    }
    /// Constant-size activation: no collection scan or child ownership rewrite.
    /// The caller establishes host/domain eligibility before invoking cutover.
    pub fn activate<M: Memory>(&self, store: &mut Store<M>) -> Result<Module<T>> {
        self.check_store(store)?;
        let generation = store.write(self.owner, |write| {
            let (mut catalog, mut job) = self.load(write)?;
            if job.phase != MigrationPhase::Ready
                || catalog.generation != job.generation
                || catalog.active != job.source
            {
                return Err(Error::Busy);
            }
            let generation = job.generation.checked_add(1).ok_or(Error::Overflow)?;
            write.retain(self.catalog, job.target)?;
            write.release(self.catalog, job.source)?;
            write.release(self.job, job.source)?;
            catalog.schema = T::SCHEMA;
            catalog.contract = T::OBJECT_CONTRACT;
            catalog.version = T::VERSION;
            catalog.generation = generation;
            catalog.active = job.target;
            catalog.frozen = false;
            job.phase = MigrationPhase::Cleanup;
            job.cursor.clear();
            job.save(write, self.job)?;
            catalog.save(write, self.catalog)?;
            Ok(generation)
        })?;
        Ok(Module {
            owner: self.owner,
            catalog: self.catalog,
            generation,
            marker: PhantomData,
        })
    }
    pub fn abort<M: Memory>(&self, store: &mut Store<M>) -> Result<()> {
        self.check_store(store)?;
        store.write(self.owner, |write| {
            let (_, mut job) = self.load(write)?;
            if !matches!(
                job.phase,
                MigrationPhase::Copying | MigrationPhase::Validating | MigrationPhase::Ready
            ) {
                return Err(Error::Busy);
            }
            write.release(self.job, job.target)?;
            job.phase = MigrationPhase::Aborting;
            job.cursor.clear();
            job.save(write, self.job)
        })
    }
    /// Process at most `budget` ledger entries and allocator cleanup work units.
    /// Explicit nonrecursive retirement waits for pins by rotating pending
    /// entries to the tail. Recursive disposal records its durable intention
    /// immediately; surviving aliases do not block migration completion.
    /// Complete means retirement was scheduled; the shared reclaimer may still
    /// have physical allocations to free. No decoder is needed for those allocations.
    pub fn cleanup_step<M: Memory>(
        &self,
        store: &mut Store<M>,
        budget: usize,
    ) -> Result<MigrationProgress> {
        if budget == 0 {
            return Err(Error::BudgetExceeded);
        }
        self.check_store(store)?;
        store.write(self.owner, |write| {
            let (mut catalog, mut job) = self.load(write)?;
            let aborting = job.phase == MigrationPhase::Aborting;
            if !aborting && job.phase != MigrationPhase::Cleanup {
                return Err(Error::Busy);
            }
            write.reclaim_step(budget)?;
            for _ in 0..budget {
                let Some(block) = job.head else { break };
                let mut b = [0; ENTRY_SIZE as usize];
                write.read_block(self.job, block, 0, &mut b)?;
                let kind = u64_at(&b, 0);
                if kind != SOURCE && kind != SOURCE_DISPOSE && kind != TARGET {
                    return Err(Error::Corrupt("migration ledger kind"));
                }
                let resource = get_id(&b, 8, write.store_id());
                let next = read_block_id(&b, 24);
                if kind == TARGET {
                    write.release(self.job, resource)?;
                    if aborting {
                        write.dispose(resource)?;
                    }
                }
                let should_retire = !aborting && (kind == SOURCE || kind == SOURCE_DISPOSE);
                let pinned = if should_retire {
                    match write.meta(resource) {
                        Ok(_) => {
                            if kind == SOURCE_DISPOSE {
                                write.dispose(resource)?;
                                false
                            } else if write.inbound_refs(resource)? == 0 {
                                write.retire(resource)?;
                                false
                            } else {
                                true
                            }
                        }
                        Err(Error::Retired | Error::StaleHandle) => false,
                        Err(error) => return Err(error),
                    }
                } else {
                    false
                };
                if pinned {
                    if let Some(next) = next {
                        let tail = job.tail.ok_or(Error::Corrupt("migration ledger tail"))?;
                        let mut tail_bytes = [0; ENTRY_SIZE as usize];
                        write.read_block(self.job, tail, 0, &mut tail_bytes)?;
                        write_block_id(&mut tail_bytes, 24, Some(block));
                        write.write_block(self.job, tail, 0, &tail_bytes)?;
                        write_block_id(&mut b, 24, None);
                        write.write_block(self.job, block, 0, &b)?;
                        job.head = Some(next);
                        job.tail = Some(block);
                    }
                } else {
                    job.head = next;
                    if next.is_none() {
                        job.tail = None;
                    }
                    job.pending = job
                        .pending
                        .checked_sub(1)
                        .ok_or(Error::Corrupt("migration pending count"))?;
                    write.free(self.job, block)?;
                }
            }
            if job.head.is_none() {
                let survivor = if aborting { job.source } else { job.target };
                write.release(self.job, survivor)?;
                write.release(self.catalog, self.job)?;
                write.retire(self.job)?;
                catalog.job = None;
                catalog.frozen = false;
                if aborting {
                    catalog.generation =
                        catalog.generation.checked_add(1).ok_or(Error::Overflow)?;
                }
                catalog.save(write, self.catalog)?;
                job.phase = MigrationPhase::Complete;
            } else {
                job.save(write, self.job)?;
            }
            Ok(job.progress())
        })
    }
}
