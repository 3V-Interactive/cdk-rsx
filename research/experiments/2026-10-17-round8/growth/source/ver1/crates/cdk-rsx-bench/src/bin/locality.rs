//! Requested byte/range diagnostics for alternately grown independent maps.
//! Region counts are not IC page faults, charged instructions, or disk reads.
//! Payload identities distinguish checked blocks from logical private pool slots;
//! private slot creation/free does not count as a physical block allocation/free.
//! Physical allocation totals come from StoreStats, while region counters use the
//! exact requested backing ranges regardless of allocation or slot boundaries.
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::codec::Codec;
use cdk_rsx_store::storage::{
    AllocationGroup, AllocationRole, BlockWrite, ObjectType, PrivatePoolRefill, PrivateWrite,
};
use cdk_rsx_store::{
    BlockId, Memory, OwnerId, ResourceId, ResourceMeta, Result, Storage, Store, StoreRead,
    StoreWrite, VecMemory,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::path::PathBuf;

use std::rc::Rc;

const OWNER: OwnerId = OwnerId(1);
const SEED: u64 = 0x10ca_11a1_2026_1015;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Role {
    Metadata,
    Index,
    Value,
}
#[derive(Clone, Copy)]
struct Allocation {
    resource: ResourceId,
    role: Role,
    len: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum PayloadId {
    Checked(BlockId),
    PrivateSlot(u64),
}
#[derive(Clone, Copy, Debug)]
struct Event {
    offset: u64,
    len: u64,
    output_start: usize,
    role: Role,
    resource: Option<ResourceId>,
    payload: Option<PayloadId>,
}
#[derive(Default)]
struct Trace {
    enabled: bool,
    events: Vec<Event>,
}
#[derive(Clone, Default)]
struct Meter(Rc<RefCell<Trace>>);
impl Meter {
    fn begin(&self) {
        let mut trace = self.0.borrow_mut();
        trace.events.clear();
        trace.enabled = true;
    }
    fn finish(&self) -> Vec<Event> {
        let mut trace = self.0.borrow_mut();
        trace.enabled = false;
        std::mem::take(&mut trace.events)
    }
    fn position(&self) -> usize {
        self.0.borrow().events.len()
    }
    fn classify_payload(
        &self,
        before: usize,
        resource: ResourceId,
        payload: Option<PayloadId>,
        out: &[u8],
        role: Role,
    ) {
        if out.is_empty() {
            return;
        }
        let mut trace = self.0.borrow_mut();
        if !trace.enabled {
            return;
        }
        // Payload reads end with one exact backing range, copied or lent.
        // Fail closed if that implementation changes.
        assert!(
            trace.events.len() > before,
            "payload read omitted backing read"
        );
        let last = trace.events.last_mut().unwrap();
        assert_eq!(
            last.len,
            out.len() as u64,
            "payload read no longer ends with one exact backing read"
        );
        assert_eq!(
            last.output_start,
            out.as_ptr() as usize,
            "payload final backing read used a different output buffer"
        );
        last.role = role;
        last.resource = Some(resource);
        last.payload = payload;
    }
}
struct TracedMemory {
    inner: VecMemory,
    meter: Meter,
}
impl Memory for TracedMemory {
    fn fresh_store_id(&self) -> Result<cdk_rsx_store::StoreId> {
        self.inner.fresh_store_id()
    }
    fn expected_store_id(&self) -> Option<cdk_rsx_store::StoreId> {
        self.inner.expected_store_id()
    }
    fn validate_store_id(&self, id: cdk_rsx_store::StoreId) -> Result<()> {
        self.inner.validate_store_id(id)
    }
    fn supports_storage(&self, storage: Storage) -> bool {
        self.inner.supports_storage(storage)
    }
    fn storage_len(&self, storage: Storage) -> Result<u64> {
        self.inner.storage_len(storage)
    }
    fn grow_storage(&mut self, storage: Storage, len: u64) -> Result<()> {
        self.inner.grow_storage(storage, len)
    }
    fn len(&self) -> u64 {
        self.inner.len()
    }
    fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.inner.grow_to(len)
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        self.inner.read(offset, out)?;
        let mut trace = self.meter.0.borrow_mut();
        if trace.enabled && !out.is_empty() {
            trace.events.push(Event {
                offset,
                len: out.len() as u64,
                output_start: out.as_ptr() as usize,
                role: Role::Metadata,
                resource: None,
                payload: None,
            });
        }
        Ok(())
    }
    fn with_bytes<T>(
        &self,
        offset: u64,
        len: usize,
        scratch: &mut Vec<u8>,
        f: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.inner.with_bytes(offset, len, scratch, |bytes| {
            {
                let mut trace = self.meter.0.borrow_mut();
                if trace.enabled && !bytes.is_empty() {
                    trace.events.push(Event {
                        offset,
                        len: bytes.len() as u64,
                        output_start: bytes.as_ptr() as usize,
                        role: Role::Metadata,
                        resource: None,
                        payload: None,
                    });
                }
            }
            f(bytes)
        })
    }
    fn write(&mut self, offset: u64, data: &[u8]) -> Result<()> {
        self.inner.write(offset, data)
    }
}
#[derive(Default)]
struct Catalog {
    allocations: BTreeMap<BlockId, Allocation>,
    groups: BTreeMap<AllocationGroup, Allocation>,
    private_slots: BTreeMap<u64, Allocation>,
}
impl Catalog {
    fn private_allocation(
        &self,
        address: u64,
        offset: u64,
        len: usize,
    ) -> Option<(PayloadId, Allocation)> {
        let end = address.checked_add(offset)?.checked_add(len as u64)?;
        if let Some((&start, allocation)) = self.private_slots.range(..=address).next_back() {
            if address >= start && end <= start.checked_add(allocation.len)? {
                return Some((PayloadId::PrivateSlot(start), *allocation));
            }
        }
        let (block, allocation) = self
            .allocations
            .range(
                ..=BlockId {
                    offset: address,
                    incarnation: u64::MAX,
                },
            )
            .next_back()?;
        let start = block.payload_address().ok()?;
        (address >= start && end <= start.checked_add(allocation.len)?)
            .then_some((PayloadId::Checked(*block), *allocation))
    }
}
struct TracedRead<'a, S: StoreRead + ?Sized> {
    inner: &'a S,
    meter: &'a Meter,
    catalog: &'a Catalog,
}
impl<S: StoreRead + ?Sized> StoreRead for TracedRead<'_, S> {
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let before = self.meter.position();
        self.inner
            .with_object_bytes(resource, layout, offset, len, &mut |bytes| {
                self.meter
                    .classify_payload(before, resource, None, bytes, Role::Metadata);
                f(bytes)
            })
    }
    unsafe fn read_private_block(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        let before = self.meter.position();
        let (identity, allocation) = self
            .catalog
            .private_allocation(address, offset, out.len())
            .expect("private read omitted allocation registration");
        assert_eq!(allocation.resource, resource);
        // SAFETY: Forward the caller's unchanged private-link proof and range.
        unsafe {
            self.inner
                .read_private_block(resource, address, offset, out)?;
        }
        self.meter
            .classify_payload(before, resource, Some(identity), out, allocation.role);
        Ok(())
    }
    unsafe fn with_private_bytes(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let before = self.meter.position();
        let (identity, allocation) = self
            .catalog
            .private_allocation(address, offset, len)
            .expect("private read omitted allocation registration");
        assert_eq!(allocation.resource, resource);
        // SAFETY: Forward the caller's unchanged private-link proof and range;
        // classification only observes the borrowed bytes within the callback.
        unsafe {
            self.inner
                .with_private_bytes(resource, address, offset, len, &mut |bytes| {
                    self.meter.classify_payload(
                        before,
                        resource,
                        Some(identity),
                        bytes,
                        allocation.role,
                    );
                    f(bytes)
                })
        }
    }
    fn store_id(&self) -> cdk_rsx_store::StoreId {
        self.inner.store_id()
    }
    fn reference_depth(&self, resource: ResourceId) -> Result<Option<u32>> {
        self.inner.reference_depth(resource)
    }
    fn owner(&self) -> OwnerId {
        self.inner.owner()
    }
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64> {
        self.inner.inbound_refs(resource)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.inner.meta(id)
    }
    fn storage(&self, id: ResourceId) -> Result<Storage> {
        self.inner.storage(id)
    }
    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        self.inner.block_len(resource, block)
    }
    fn with_read_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let before = self.meter.position();
        let role = self
            .catalog
            .allocations
            .get(&block)
            .map(|allocation| {
                assert_eq!(allocation.resource, resource);
                allocation.role
            })
            .unwrap_or(Role::Metadata);
        self.inner
            .with_read_bytes(resource, block, range, &mut |bytes| {
                self.meter.classify_payload(
                    before,
                    resource,
                    Some(PayloadId::Checked(block)),
                    bytes,
                    role,
                );
                f(bytes)
            })
    }
    fn with_bounded_block_bytes(
        &self,
        resource: ResourceId,
        block: BlockId,
        minimum: u64,
        maximum: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let before = self.meter.position();
        let role = self
            .catalog
            .allocations
            .get(&block)
            .map(|allocation| {
                assert_eq!(allocation.resource, resource);
                allocation.role
            })
            .unwrap_or(Role::Metadata);
        self.inner
            .with_bounded_block_bytes(resource, block, minimum, maximum, &mut |bytes| {
                self.meter.classify_payload(
                    before,
                    resource,
                    Some(PayloadId::Checked(block)),
                    bytes,
                    role,
                );
                f(bytes)
            })
    }
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        let before = self.meter.position();
        self.inner.read_block(resource, block, offset, out)?;
        let role = self
            .catalog
            .allocations
            .get(&block)
            .map(|allocation| {
                assert_eq!(allocation.resource, resource);
                allocation.role
            })
            .unwrap_or(Role::Metadata);
        self.meter
            .classify_payload(before, resource, Some(PayloadId::Checked(block)), out, role);
        Ok(())
    }
}
struct TracedWrite<'a, S: StoreWrite + ?Sized> {
    inner: &'a mut S,
    catalog: &'a mut Catalog,
    shared: bool,
}
impl<S: StoreWrite + ?Sized> StoreRead for TracedWrite<'_, S> {
    fn with_object_bytes(
        &self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        len: usize,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.inner
            .with_object_bytes(resource, layout, offset, len, f)
    }
    unsafe fn read_private_block(
        &self,
        resource: ResourceId,
        address: u64,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        // SAFETY: Forward the caller's unchanged private-link proof and range.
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
        // SAFETY: Forward the caller's unchanged private-link proof and range.
        unsafe {
            self.inner
                .with_private_bytes(resource, address, offset, len, f)
        }
    }
    fn reference_depth(&self, resource: ResourceId) -> Result<Option<u32>> {
        self.inner.reference_depth(resource)
    }
    fn store_id(&self) -> cdk_rsx_store::StoreId {
        self.inner.store_id()
    }
    fn owner(&self) -> OwnerId {
        self.inner.owner()
    }
    fn inbound_refs(&self, resource: ResourceId) -> Result<u64> {
        self.inner.inbound_refs(resource)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        self.inner.meta(id)
    }
    fn storage(&self, id: ResourceId) -> Result<Storage> {
        self.inner.storage(id)
    }
    fn block_len(&self, resource: ResourceId, block: BlockId) -> Result<u64> {
        self.inner.block_len(resource, block)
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
    fn read_block(
        &self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        out: &mut [u8],
    ) -> Result<()> {
        self.inner.read_block(resource, block, offset, out)
    }
}
impl<S: StoreWrite + ?Sized> StoreWrite for TracedWrite<'_, S> {
    fn alloc_private(&mut self, resource: ResourceId, len: u64, prefix: &[u8]) -> Result<u64> {
        let address = self.inner.alloc_private(resource, len, prefix)?;
        let previous = self.catalog.private_slots.insert(
            address,
            Allocation {
                resource,
                role: Role::Index,
                len,
            },
        );
        assert!(previous.is_none(), "private allocation reused a live slot");
        Ok(address)
    }
    fn alloc_private_with_refill(
        &mut self,
        resource: ResourceId,
        len: u64,
        prefix: &[u8],
        refill: PrivatePoolRefill,
    ) -> Result<u64> {
        let address = self.inner.alloc_private_with_refill(resource, len, prefix, refill)?;
        let previous = self.catalog.private_slots.insert(
            address,
            Allocation { resource, role: Role::Index, len },
        );
        assert!(previous.is_none(), "private allocation reused a live slot");
        Ok(address)
    }
    unsafe fn write_private_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[PrivateWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        // SAFETY: Forward the caller's unchanged private-link proofs and ranges.
        unsafe { self.inner.write_private_blocks(resource, writes, meta) }
    }
    unsafe fn free_private_slot(&mut self, resource: ResourceId, address: u64) -> Result<()> {
        let allocation = self
            .catalog
            .private_slots
            .get(&address)
            .expect("private free omitted slot registration");
        assert_eq!(allocation.resource, resource);
        // SAFETY: Forward the caller's unchanged live-slot proof. Releasing a
        // logical slot need not release its physical backing slab.
        unsafe {
            self.inner.free_private_slot(resource, address)?;
        }
        self.catalog.private_slots.remove(&address);
        Ok(())
    }
    unsafe fn free_private_slots(&mut self, resource: ResourceId, addresses: &[u64]) -> Result<()> {
        for address in addresses {
            let allocation = self
                .catalog
                .private_slots
                .get(address)
                .expect("private free omitted slot registration");
            assert_eq!(allocation.resource, resource);
        }
        // SAFETY: forward the caller's unchanged live-slot and reference proofs.
        unsafe { self.inner.free_private_slots(resource, addresses)? };
        for address in addresses {
            self.catalog.private_slots.remove(address);
        }
        Ok(())
    }
    fn write_object_bytes(
        &mut self,
        resource: ResourceId,
        layout: ObjectType,
        offset: usize,
        data: &[u8],
    ) -> Result<()> {
        self.inner
            .write_object_bytes(resource, layout, offset, data)
    }
    fn create_ranked(&mut self, kind: u32, schema: u64, depth: u32) -> Result<ResourceId> {
        self.inner.create_ranked(kind, schema, depth)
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
    fn abort(&mut self, error: cdk_rsx_store::Error) -> ! {
        self.inner.abort(error);
    }
    fn create(&mut self, kind: u32, schema: u64) -> Result<ResourceId> {
        self.inner.create(kind, schema)
    }
    fn set_meta(&mut self, id: ResourceId, meta: ResourceMeta) -> Result<()> {
        self.inner.set_meta(id, meta)
    }
    fn alloc(&mut self, resource: ResourceId, len: u64) -> Result<BlockId> {
        let block = self.inner.alloc(resource, len)?;
        self.catalog.allocations.insert(
            block,
            Allocation {
                resource,
                role: Role::Index,
                len,
            },
        );
        Ok(block)
    }
    fn alloc_initialized(
        &mut self,
        resource: ResourceId,
        len: u64,
        data: &[u8],
    ) -> Result<BlockId> {
        let block = self.inner.alloc_initialized(resource, len, data)?;
        self.catalog.allocations.insert(
            block,
            Allocation {
                resource,
                role: Role::Index,
                len,
            },
        );
        Ok(block)
    }
    fn new_group(&mut self, resource: ResourceId, role: AllocationRole) -> Result<AllocationGroup> {
        let group = self.inner.new_group(resource, role)?;
        let role = match role {
            AllocationRole::Index => Role::Index,
            AllocationRole::Payload => Role::Value,
            AllocationRole::General => Role::Metadata,
        };
        self.catalog.groups.insert(
            group,
            Allocation {
                resource,
                role,
                len: 0,
            },
        );
        Ok(group)
    }
    fn alloc_in(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        len: u64,
    ) -> Result<BlockId> {
        let mut allocation = *self.catalog.groups.get(&group).expect("unregistered group");
        allocation.len = len;
        assert_eq!(allocation.resource, resource);
        let block = if self.shared {
            self.inner.alloc(resource, len)?
        } else {
            self.inner.alloc_in(resource, group, len)?
        };
        self.catalog.allocations.insert(block, allocation);
        Ok(block)
    }
    fn trim_group(
        &mut self,
        resource: ResourceId,
        group: AllocationGroup,
        budget: usize,
    ) -> Result<usize> {
        self.inner.trim_group(resource, group, budget)
    }
    fn write_block(
        &mut self,
        resource: ResourceId,
        block: BlockId,
        offset: u64,
        data: &[u8],
    ) -> Result<()> {
        self.inner.write_block(resource, block, offset, data)
    }
    fn write_blocks(
        &mut self,
        resource: ResourceId,
        writes: &[BlockWrite<'_>],
        meta: Option<ResourceMeta>,
    ) -> Result<()> {
        self.inner.write_blocks(resource, writes, meta)
    }
    fn free(&mut self, resource: ResourceId, block: BlockId) -> Result<()> {
        self.inner.free(resource, block)?;
        self.catalog.allocations.remove(&block);
        Ok(())
    }
    fn retire(&mut self, resource: ResourceId) -> Result<()> {
        self.inner.retire(resource)
    }
    fn dispose(&mut self, resource: ResourceId) -> Result<()> {
        self.inner.dispose(resource)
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Value<const N: usize>([u8; N]);
impl<const N: usize> Value<N> {
    fn expected(map: usize, key: u64) -> Self {
        assert!(N >= 16);
        let mut bytes = [0_u8; N];
        let identity = key.wrapping_mul(3).wrapping_add(map as u64);
        for (index, byte) in bytes.iter_mut().enumerate() {
            *byte = identity.wrapping_mul(17).wrapping_add(index as u64 * 29) as u8;
        }
        bytes[..8].copy_from_slice(&key.to_le_bytes());
        bytes[8..16].copy_from_slice(&(map as u64).to_le_bytes());
        Self(bytes)
    }
}
impl<const N: usize> Codec for Value<N> {
    const SCHEMA: u64 = 0x10ca_1100_0000_0000 | N as u64;
    const MAX_SIZE: usize = N;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(bytes.try_into().map_err(|_| {
            cdk_rsx_store::Error::Corrupt("benchmark value length")
        })?))
    }
}

#[derive(Default)]
struct Counts {
    calls: u64,
    bytes: u64,
    regions4k: BTreeSet<u64>,
    regions64k: BTreeSet<u64>,
}
impl Counts {
    fn add(&mut self, event: &Event) {
        self.calls += 1;
        self.bytes += event.len;
        for region in event.offset / 4096..=(event.offset + event.len - 1) / 4096 {
            self.regions4k.insert(region);
        }
        for region in event.offset / 65536..=(event.offset + event.len - 1) / 65536 {
            self.regions64k.insert(region);
        }
    }
}
#[derive(Default)]
struct Summary {
    operations: u64,
    total: Counts,
    metadata: Counts,
    index: Counts,
    value: Counts,
    operation_regions4k: u64,
    operation_regions64k: u64,
    max_operation_regions4k: u64,
    unrelated_resource_bytes: u64,
    checksum: u64,
}
impl Summary {
    fn add(
        &mut self,
        events: &[Event],
        expected_resource: ResourceId,
        expected_value_payloads: usize,
        expected_value_bytes: u64,
    ) {
        let mut operation = Counts::default();
        let mut value_payloads = BTreeSet::new();
        let mut value_bytes = 0;
        for event in events {
            self.total.add(event);
            operation.add(event);
            match event.role {
                Role::Metadata => self.metadata.add(event),
                Role::Index => self.index.add(event),
                Role::Value => {
                    self.value.add(event);
                    value_bytes += event.len;
                    value_payloads.insert(event.payload.unwrap());
                }
            }
            if event
                .resource
                .is_some_and(|resource| resource != expected_resource)
            {
                self.unrelated_resource_bytes += event.len;
            }
        }
        assert_eq!(
            value_payloads.len(),
            expected_value_payloads,
            "operation fetched an unexpected number of value payloads"
        );
        assert_eq!(
            value_bytes, expected_value_bytes,
            "operation fetched extra or missing value payload bytes"
        );
        assert_eq!(
            self.unrelated_resource_bytes, 0,
            "read crossed into another map's collection bytes"
        );
        self.operations += 1;
        self.operation_regions4k += operation.regions4k.len() as u64;
        self.operation_regions64k += operation.regions64k.len() as u64;
        self.max_operation_regions4k = self
            .max_operation_regions4k
            .max(operation.regions4k.len() as u64);
    }
    fn csv(&self, value_bytes: usize, placement: &str, workload: &str, entries: usize) -> String {
        let columns = [
            self.operations,
            self.total.calls,
            self.total.bytes,
            self.metadata.calls,
            self.metadata.bytes,
            self.index.calls,
            self.index.bytes,
            self.value.calls,
            self.value.bytes,
            self.total.regions4k.len() as u64,
            self.total.regions64k.len() as u64,
            self.metadata.regions4k.len() as u64,
            self.metadata.regions64k.len() as u64,
            self.index.regions4k.len() as u64,
            self.index.regions64k.len() as u64,
            self.value.regions4k.len() as u64,
            self.value.regions64k.len() as u64,
            self.operation_regions4k,
            self.operation_regions64k,
            self.max_operation_regions4k,
            self.unrelated_resource_bytes,
            self.checksum,
        ]
        .map(|value| value.to_string())
        .join(",");
        format!("{placement},{value_bytes},{entries},{workload},{columns}\n")
    }
}
fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

fn run<const N: usize>(
    entries: usize,
    operations: usize,
    shared: bool,
    output: &mut String,
    allocation_output: &mut String,
) {
    let placement = if shared { "shared" } else { "affinity" };
    let meter = Meter::default();
    let mut store = Store::format(TracedMemory {
        inner: VecMemory::new(),
        meter: meter.clone(),
    })
    .unwrap();
    let mut catalog = Catalog::default();
    let maps: [Map<u64, Value<N>>; 3] = store
        .write(OWNER, |tx| {
            let mut tx = TracedWrite {
                inner: tx,
                catalog: &mut catalog,
                shared,
            };
            Ok([Map::new(&mut tx)?, Map::new(&mut tx)?, Map::new(&mut tx)?])
        })
        .unwrap();
    // Every three puts target A, B and C in that order. No grouped-map setup.
    for start in (0..entries).step_by(32) {
        store
            .write(OWNER, |tx| {
                let mut tx = TracedWrite {
                    inner: tx,
                    catalog: &mut catalog,
                    shared,
                };
                for key in start..(start + 32).min(entries) {
                    for (map_index, map) in maps.iter().enumerate() {
                        map.put(
                            &mut tx,
                            key as u64 * 2,
                            Value::expected(map_index, key as u64 * 2),
                        )?;
                    }
                }
                Ok(())
            })
            .unwrap();
    }
    for (workload, mixed, missing, contains) in [
        ("a_get_hit", false, false, false),
        ("a_get_miss", false, true, false),
        ("a_contains", false, false, true),
        ("mixed_get_hit", true, false, false),
    ] {
        let mut summary = Summary::default();
        let mut seed = SEED;
        for operation in 0..operations {
            let map_index = if mixed { operation % 3 } else { 0 };
            let key = random(&mut seed) % entries as u64 * 2 + u64::from(missing);
            meter.begin();
            let checksum = store
                .read(OWNER, |read| {
                    let read = TracedRead {
                        inner: read,
                        meter: &meter,
                        catalog: &catalog,
                    };
                    if contains {
                        assert!(maps[map_index].contains_key(&read, &key)?);
                        Ok(key)
                    } else {
                        let value = maps[map_index].get(&read, &key)?;
                        if missing {
                            assert_eq!(value, None);
                            Ok(0)
                        } else {
                            assert_eq!(value, Some(Value::expected(map_index, key)));
                            Ok(key + map_index as u64)
                        }
                    }
                })
                .unwrap();
            let events = meter.finish();
            summary.add(
                &events,
                maps[map_index].id(),
                usize::from(!missing && !contains),
                if missing || contains { 0 } else { N as u64 },
            );
            summary.checksum = summary.checksum.wrapping_add(checksum);
        }
        output.push_str(&summary.csv(N, placement, workload, entries));
    }
    let mut summary = Summary::default();
    meter.begin();
    store
        .read(OWNER, |read| {
            let read = TracedRead {
                inner: read,
                meter: &meter,
                catalog: &catalog,
            };
            let mut cursor = maps[0].cursor(&read, Bound::Unbounded)?;
            for key in 0..entries {
                assert_eq!(cursor.next_key(&read)?, Some(key as u64 * 2));
                let events = meter.finish();
                summary.add(&events, maps[0].id(), 0, 0);
                summary.checksum = summary.checksum.wrapping_add(key as u64 * 2);
                meter.begin();
            }
            assert_eq!(cursor.next_key(&read)?, None);
            Ok(())
        })
        .unwrap();
    let finish_events = meter.finish();
    // Include the terminating cursor check; it is an operation even without a key.
    summary.add(&finish_events, maps[0].id(), 0, 0);
    output.push_str(&summary.csv(N, placement, "a_keys", entries));
    let stats = store.stats().unwrap();
    allocation_output.push_str(&format!(
        "{placement},{N},{entries},{},{},{},{},{},{},{},{},{},{}\n",
        stats.physical_bytes,
        stats.logical_bytes,
        stats.allocated_blocks,
        stats.allocated_bytes,
        stats.allocation_groups,
        stats.group_reserved_bytes,
        stats.live_resources,
        stats.private_slots,
        stats.private_slot_bytes,
        stats.pool_reserved_bytes
    ));
}
fn main() {
    let mut output_path = PathBuf::from("benchmarks/results/locality");
    let mut entries = 4096;
    let mut operations = 4096;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => output_path = args.next().expect("--out value").into(),
            "--entries" => entries = args.next().expect("--entries value").parse().unwrap(),
            "--operations" => {
                operations = args.next().expect("--operations value").parse().unwrap()
            }
            _ => panic!("unknown argument {arg}"),
        }
    }
    assert!(entries > 0 && operations > 0);
    std::fs::create_dir_all(&output_path).unwrap();
    let mut csv = String::from(
        "placement,value_bytes,entries_per_map,workload,operations,reads,read_bytes,metadata_reads,metadata_bytes,index_reads,index_bytes,value_reads,value_bytes_read,distinct_4k,distinct_64k,metadata_4k,metadata_64k,index_4k,index_64k,value_4k,value_64k,sum_operation_4k,sum_operation_64k,max_operation_4k,unrelated_map_bytes,checksum\n",
    );
    let mut allocations = String::from(
        "placement,value_bytes,entries_per_map,physical_bytes,logical_bytes,allocated_blocks,allocated_bytes,allocation_groups,group_reserved_bytes,live_resources,private_slots,private_slot_bytes,pool_reserved_bytes\n",
    );
    for shared in [true, false] {
        run::<16>(entries, operations, shared, &mut csv, &mut allocations);
        run::<1024>(entries, operations, shared, &mut csv, &mut allocations);
    }
    std::fs::write(output_path.join("allocation.csv"), allocations).unwrap();
    std::fs::write(output_path.join("summary.csv"), csv).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_and_object_reads_preserve_backing_ranges_without_metadata_fallback() {
        let meter = Meter::default();
        let mut store = Store::format(TracedMemory {
            inner: VecMemory::new(),
            meter: meter.clone(),
        })
        .unwrap();
        let mut catalog = Catalog::default();
        let layout = ObjectType {
            kind: 701,
            schema: 702,
            size: 16,
        };
        let (resource, block) = store
            .write(OWNER, |tx| {
                let mut tx = TracedWrite {
                    inner: tx,
                    catalog: &mut catalog,
                    shared: false,
                };
                let resource = tx.create(layout.kind, layout.schema)?;
                let block = tx.alloc_initialized(resource, 16, &[1; 16])?;
                tx.set_meta(
                    resource,
                    ResourceMeta {
                        kind: layout.kind,
                        schema: layout.schema,
                        root: Some(block),
                        len: 16,
                        ..Default::default()
                    },
                )?;
                Ok((resource, block))
            })
            .unwrap();
        store
            .read(OWNER, |inner| {
                let read = TracedRead {
                    inner,
                    meter: &meter,
                    catalog: &catalog,
                };
                // Admit the owner before exercising its known-live private link.
                assert_eq!(read.meta(resource)?.root, Some(block));
                let private = block.payload_address()?;
                meter.begin();
                let mut copied = [0; 3];
                // SAFETY: This allocation was just created for this admitted owner,
                // remains live for the immutable scope, and 4..7 fits its 16 bytes.
                unsafe {
                    read.read_private_block(resource, private, 4, &mut copied)?;
                }
                assert_eq!(copied, [1; 3]);
                let copied_events = meter.finish();
                assert_eq!(copied_events.len(), 1);
                assert_eq!(copied_events[0].len, 3);
                assert_eq!(copied_events[0].role, Role::Index);
                assert_eq!(copied_events[0].resource, Some(resource));
                assert_eq!(copied_events[0].payload, Some(PayloadId::Checked(block)));
                meter.begin();
                // SAFETY: The identical valid allocation range is borrowed only for
                // this callback, without any mutation or escaping pointer.
                unsafe {
                    read.with_private_bytes(resource, private, 4, 3, &mut |bytes| {
                        assert_eq!(bytes, &[1; 3]);
                        Ok(())
                    })?;
                }
                let borrowed_events = meter.finish();
                assert_eq!(borrowed_events.len(), 1);
                assert_eq!(borrowed_events[0].offset, copied_events[0].offset);
                assert_eq!(borrowed_events[0].len, 3);
                assert_eq!(borrowed_events[0].role, Role::Index);
                assert_eq!(borrowed_events[0].payload, Some(PayloadId::Checked(block)));
                // Admission may inspect authority; repeat access must fetch only the
                // selected object field, with no added diagnostic metadata reads.
                read.with_object_bytes(resource, layout, 4, 3, &mut |_| Ok(()))?;
                meter.begin();
                read.with_object_bytes(resource, layout, 4, 3, &mut |bytes| {
                    assert_eq!(bytes, &[1; 3]);
                    Ok(())
                })?;
                let object_events = meter.finish();
                assert_eq!(object_events.len(), 1);
                assert_eq!(object_events[0].offset, copied_events[0].offset);
                assert_eq!(object_events[0].len, 3);
                assert_eq!(object_events[0].resource, Some(resource));
                Ok(())
            })
            .unwrap();
        store
            .write(OWNER, |inner| {
                let mut tx = TracedWrite {
                    inner,
                    catalog: &mut catalog,
                    shared: false,
                };
                assert_eq!(tx.meta(resource)?.root, Some(block));
                // Remove the owning reference before releasing the private block.
                tx.set_meta(
                    resource,
                    ResourceMeta {
                        kind: layout.kind,
                        schema: layout.schema,
                        ..Default::default()
                    },
                )?;
                // This object uses a checked allocation rather than a pool slot.
                tx.free(resource, block)?;
                Ok(())
            })
            .unwrap();
        assert!(
            catalog
                .private_allocation(block.payload_address().unwrap(), 0, 1)
                .is_none()
        );
    }

    #[test]
    fn pooled_slot_reads_track_logical_payloads_and_exact_backing_ranges() {
        let meter = Meter::default();
        let mut store = Store::format(TracedMemory {
            inner: VecMemory::new(),
            meter: meter.clone(),
        })
        .unwrap();
        let mut catalog = Catalog::default();
        let (resource, slots) = store
            .write(OWNER, |inner| {
                let mut tx = TracedWrite {
                    inner,
                    catalog: &mut catalog,
                    shared: false,
                };
                let resource = tx.create(703, 704)?;
                let mut slots = [0; 3];
                for (index, slot) in slots.iter_mut().enumerate() {
                    *slot = tx.alloc_private(resource, 16, &[index as u8 + 1; 4])?;
                }
                Ok((resource, slots))
            })
            .unwrap();
        let stats = store.stats().unwrap();
        assert_eq!(stats.private_slots, 3);
        assert!(stats.pool_reserved_bytes > 0);
        assert_eq!(catalog.private_slots.len(), 3);
        // The adapter does not invent one checked physical allocation per slot.
        assert!(catalog.allocations.is_empty());
        store
            .read(OWNER, |inner| {
                let read = TracedRead {
                    inner,
                    meter: &meter,
                    catalog: &catalog,
                };
                assert_eq!(read.meta(resource)?.kind, 703);
                for (index, &address) in slots.iter().enumerate() {
                    meter.begin();
                    // SAFETY: Each slot was allocated to this admitted resource;
                    // its sixteen initialized bytes remain live in this scope.
                    unsafe {
                        read.with_private_bytes(resource, address, 2, 5, &mut |bytes| {
                            assert_eq!(bytes, &[index as u8 + 1, index as u8 + 1, 0, 0, 0]);
                            Ok(())
                        })?;
                    }
                    let events = meter.finish();
                    assert_eq!(events.len(), 1);
                    assert_eq!(events[0].offset, address + 2);
                    assert_eq!(events[0].len, 5);
                    assert_eq!(events[0].resource, Some(resource));
                    assert_eq!(events[0].role, Role::Index);
                    assert_eq!(events[0].payload, Some(PayloadId::PrivateSlot(address)));
                }
                Ok(())
            })
            .unwrap();
        store
            .write(OWNER, |inner| {
                let mut tx = TracedWrite {
                    inner,
                    catalog: &mut catalog,
                    shared: false,
                };
                assert_eq!(tx.meta(resource)?.kind, 703);
                // SAFETY: This live slot belongs to the admitted resource and no
                // collection link points to it in this diagnostic fixture.
                unsafe {
                    tx.free_private_slot(resource, slots[1])?;
                }
                Ok(())
            })
            .unwrap();
        assert_eq!(store.stats().unwrap().private_slots, 2);
        assert!(catalog.private_allocation(slots[1], 0, 1).is_none());
        assert!(catalog.private_allocation(slots[0], 0, 16).is_some());
        assert!(catalog.private_allocation(slots[2], 0, 16).is_some());
    }

    #[test]
    fn small_matrix_checks_every_value_and_payload_boundary() {
        let mut csv = String::new();
        let mut allocations = String::new();
        for shared in [true, false] {
            run::<16>(48, 64, shared, &mut csv, &mut allocations);
            run::<1024>(48, 64, shared, &mut csv, &mut allocations);
        }
        assert_eq!(csv.lines().count(), 20);
        assert_eq!(allocations.lines().count(), 4);
    }
    #[test]
    fn range_accounting_counts_crossings_and_overlaps_exactly() {
        let mut counts = Counts::default();
        counts.add(&Event {
            offset: 4095,
            len: 2,
            output_start: 0,
            role: Role::Index,
            resource: None,
            payload: None,
        });
        counts.add(&Event {
            offset: 65535,
            len: 2,
            output_start: 0,
            role: Role::Value,
            resource: None,
            payload: None,
        });
        counts.add(&Event {
            offset: 4096,
            len: 1,
            output_start: 0,
            role: Role::Index,
            resource: None,
            payload: None,
        });
        assert_eq!(counts.calls, 3);
        assert_eq!(counts.bytes, 5);
        assert_eq!(counts.regions4k.len(), 4);
        assert_eq!(counts.regions64k.len(), 2);
    }
}
