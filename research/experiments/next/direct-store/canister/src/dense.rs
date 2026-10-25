use cdk_rsx_store::{
    memory::{Memory, Storage},
    storage::{AllocationGroup, AllocationRole, BlockWrite},
    *,
};
const TABLE: u64 = 2 * 1024 * 1024;
const ENTRY: u64 = if cfg!(feature = "compact-authority") {
    16
} else {
    40
};
#[derive(Clone, Copy)]
struct Entry {
    offset: u64,
    len: u64,
    capacity: u64,
    owner: u64,
    generation: u64,
}
impl Entry {
    fn bytes(self) -> [u8; ENTRY as usize] {
        let mut b = [0; ENTRY as usize];
        if cfg!(feature = "compact-authority") {
            b[..4].copy_from_slice(&(self.offset as u32).to_le_bytes());
            b[4..6].copy_from_slice(&(self.len as u16).to_le_bytes());
            b[6..8].copy_from_slice(&(self.owner as u16).to_le_bytes());
            b[8..16].copy_from_slice(&self.generation.to_le_bytes());
        } else {
            for (i, v) in [
                self.offset,
                self.len,
                self.capacity,
                self.owner,
                self.generation,
            ]
            .into_iter()
            .enumerate()
            {
                b[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
            }
        }
        b
    }
    fn decode(b: &[u8]) -> Self {
        if cfg!(feature = "compact-authority") {
            let len = u16::from_le_bytes(b[4..6].try_into().unwrap()) as u64;
            Self {
                offset: u32::from_le_bytes(b[..4].try_into().unwrap()) as u64,
                len,
                capacity: len.max(8).next_power_of_two(),
                owner: u16::from_le_bytes(b[6..8].try_into().unwrap()) as u64,
                generation: u64::from_le_bytes(b[8..16].try_into().unwrap()),
            }
        } else {
            let w = |n| u64::from_le_bytes(b[n..n + 8].try_into().unwrap());
            Self {
                offset: w(0),
                len: w(8),
                capacity: w(16),
                owner: w(24),
                generation: w(32),
            }
        }
    }
}
struct Resource {
    meta: ResourceMeta,
    depth: Option<u32>,
    live: bool,
}
pub struct Dense<M: Memory> {
    memory: M,
    id: StoreId,
    resources: Vec<Resource>,
    groups: Vec<ResourceId>,
    next_entry: u64,
    free_entries: Vec<u64>,
    free_heads: [u64; 32],
    high: u64,
    serial: u64,
    pub reused: u64,
}
impl<M: Memory> Dense<M> {
    pub fn new(mut memory: M) -> Result<Self> {
        let id = memory.fresh_store_id()?;
        memory.grow_to(TABLE)?;
        Ok(Self {
            memory,
            id,
            resources: vec![],
            groups: vec![],
            next_entry: 1,
            free_entries: vec![],
            free_heads: [0; 32],
            high: TABLE,
            serial: 0,
            reused: 0,
        })
    }
    pub fn bytes(&self) -> u64 {
        self.high
    }
    fn resource(&self, id: ResourceId) -> Result<&Resource> {
        if id.store_id() != self.id {
            return Err(Error::WrongStore);
        }
        if id.serial() != 1 {
            return Err(Error::StaleHandle);
        }
        let r = self
            .resources
            .get(id.slot().checked_sub(1).ok_or(Error::StaleHandle)? as usize)
            .ok_or(Error::StaleHandle)?;
        if !r.live {
            return Err(Error::StaleHandle);
        }
        Ok(r)
    }
    fn preflight(&self, id: ResourceId) -> Result<()> {
        self.resource(id)?
            .meta
            .revision
            .checked_add(1)
            .ok_or(Error::Overflow)?;
        Ok(())
    }
    fn changed(&mut self, id: ResourceId) -> Result<()> {
        self.resource(id)?;
        let r = &mut self.resources[id.slot() as usize - 1];
        r.meta.revision = r.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        Ok(())
    }
    fn entry(&self, id: ResourceId, b: BlockId) -> Result<Entry> {
        self.resource(id)?;
        if b.offset == 0 || b.offset >= self.next_entry {
            return Err(Error::StaleHandle);
        }
        let mut scratch = vec![];
        let e =
            self.memory
                .with_bytes(b.offset * ENTRY, ENTRY as usize, &mut scratch, |bytes| {
                    Ok(Entry::decode(bytes))
                })?;
        if e.generation != b.incarnation || e.generation == 0 {
            return Err(Error::StaleHandle);
        }
        if e.owner != id.slot() {
            return Err(Error::WrongOwner);
        }
        Ok(e)
    }
    fn range(&self, id: ResourceId, b: BlockId, offset: u64, len: usize) -> Result<u64> {
        let e = self.entry(id, b)?;
        if offset.checked_add(len as u64).ok_or(Error::Overflow)? > e.len {
            return Err(Error::Bounds);
        }
        Ok(e.offset + offset)
    }
    fn create_impl(&mut self, kind: u32, schema: u64, depth: Option<u32>) -> Result<ResourceId> {
        self.resources.push(Resource {
            meta: ResourceMeta {
                kind,
                schema,
                ..Default::default()
            },
            depth,
            live: true,
        });
        let mut b = [0u8; 32];
        b[..16].copy_from_slice(&self.id.to_bytes());
        b[16..24].copy_from_slice(&(self.resources.len() as u64).to_le_bytes());
        b[24..].copy_from_slice(&1u64.to_le_bytes());
        ResourceId::decode(&b)
    }
}
impl<M: Memory> StoreRead for Dense<M> {
    fn store_id(&self) -> StoreId {
        self.id
    }
    fn owner(&self) -> OwnerId {
        OwnerId(1)
    }
    fn storage(&self, id: ResourceId) -> Result<Storage> {
        self.resource(id)?;
        Ok(Storage::Retained)
    }
    fn inbound_refs(&self, id: ResourceId) -> Result<u64> {
        self.resource(id)?;
        Ok(0)
    }
    fn reference_depth(&self, id: ResourceId) -> Result<Option<u32>> {
        Ok(self.resource(id)?.depth)
    }
    fn meta(&self, id: ResourceId) -> Result<ResourceMeta> {
        Ok(self.resource(id)?.meta.clone())
    }
    fn read_block(&self, id: ResourceId, b: BlockId, off: u64, out: &mut [u8]) -> Result<()> {
        self.memory.read(self.range(id, b, off, out.len())?, out)
    }
    fn block_len(&self, id: ResourceId, b: BlockId) -> Result<u64> {
        Ok(self.entry(id, b)?.len)
    }
    fn with_read_bytes(
        &self,
        id: ResourceId,
        b: BlockId,
        range: Option<(u64, usize)>,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let e = self.entry(id, b)?;
        let (o, n) = range.unwrap_or((0, e.len as usize));
        if o.checked_add(n as u64).ok_or(Error::Overflow)? > e.len {
            return Err(Error::Bounds);
        }
        self.memory.with_bytes(e.offset + o, n, &mut vec![], f)
    }
    fn with_bounded_block_bytes(
        &self,
        id: ResourceId,
        b: BlockId,
        min: u64,
        max: u64,
        f: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        let e = self.entry(id, b)?;
        if e.len < min || e.len > max {
            return Err(Error::Bounds);
        }
        self.memory
            .with_bytes(e.offset, e.len as usize, &mut vec![], f)
    }
}
impl<M: Memory> StoreWrite for Dense<M> {
    fn current_storage(&self) -> Storage {
        Storage::Retained
    }
    fn set_storage(&mut self, s: Storage) -> Result<Storage> {
        if s != Storage::Retained {
            return Err(Error::InvalidInput("retained experiment"));
        }
        Ok(s)
    }
    fn abort(&mut self, e: Error) -> ! {
        self.memory.abort(e)
    }
    fn fresh_token(&mut self) -> Result<u64> {
        self.serial = self.serial.checked_add(1).ok_or(Error::Overflow)?;
        Ok(self.serial)
    }
    fn create(&mut self, k: u32, s: u64) -> Result<ResourceId> {
        self.create_impl(k, s, None)
    }
    fn create_ranked(&mut self, k: u32, s: u64, d: u32) -> Result<ResourceId> {
        self.create_impl(k, s, Some(d))
    }
    fn set_meta(&mut self, id: ResourceId, mut m: ResourceMeta) -> Result<()> {
        let old = self.resource(id)?;
        if old.meta.kind != m.kind || old.meta.schema != m.schema {
            return Err(Error::WrongKind);
        }
        self.preflight(id)?;
        if let Some(b) = m.root {
            self.entry(id, b)?;
        }
        self.changed(id)?;
        m.revision = self.resources[id.slot() as usize - 1].meta.revision;
        self.resources[id.slot() as usize - 1].meta = m;
        Ok(())
    }
    fn alloc(&mut self, id: ResourceId, len: u64) -> Result<BlockId> {
        self.alloc_initialized(id, len, &[])
    }
    fn alloc_initialized(&mut self, id: ResourceId, len: u64, data: &[u8]) -> Result<BlockId> {
        self.preflight(id)?;
        if len == 0 || data.len() as u64 > len {
            return Err(Error::Bounds);
        }
        if cfg!(feature = "compact-authority")
            && (len > u16::MAX as u64
                || id.slot() > u16::MAX as u64
                || self.high > u32::MAX as u64 - 65536)
        {
            return Err(Error::Capacity);
        }
        let cap = len
            .max(8)
            .checked_next_power_of_two()
            .ok_or(Error::Capacity)?;
        let c = cap.trailing_zeros() as usize;
        if c >= 32 {
            return Err(Error::Capacity);
        }
        let off = if self.free_heads[c] != 0 {
            let o = self.free_heads[c];
            let mut b = [0; 8];
            self.memory.read(o, &mut b)?;
            self.free_heads[c] = u64::from_le_bytes(b);
            self.reused += 1;
            o
        } else {
            let o = self.high;
            self.high = self.high.checked_add(cap).ok_or(Error::Capacity)?;
            self.memory.grow_to(self.high)?;
            o
        };
        let slot = if let Some(s) = self.free_entries.pop() {
            s
        } else {
            let s = self.next_entry;
            if (s + 1) * ENTRY > TABLE {
                return Err(Error::Capacity);
            }
            self.next_entry += 1;
            s
        };
        let generation = self.fresh_token()?;
        let e = Entry {
            offset: off,
            len,
            capacity: cap,
            owner: id.slot(),
            generation,
        };
        self.memory.write(slot * ENTRY, &e.bytes())?;
        self.memory.write(off, data)?;
        let zeros = [0; 4096];
        let mut at = data.len() as u64;
        while at < len {
            let n = (len - at).min(4096) as usize;
            self.memory.write(off + at, &zeros[..n])?;
            at += n as u64;
        }
        self.changed(id)?;
        Ok(BlockId {
            offset: slot,
            incarnation: generation,
        })
    }
    fn write_blocks(
        &mut self,
        id: ResourceId,
        w: &[BlockWrite<'_>],
        m: Option<ResourceMeta>,
    ) -> Result<()> {
        self.preflight(id)?;
        if let Some(ref m) = m {
            let old = self.resource(id)?;
            if old.meta.kind != m.kind || old.meta.schema != m.schema {
                return Err(Error::WrongKind);
            }
        }
        for x in w {
            self.range(id, x.block, x.offset, x.data.len())?;
        }
        if let Some(ref m) = m {
            if let Some(b) = m.root {
                self.entry(id, b)?;
            }
        }
        for x in w {
            let off = self.range(id, x.block, x.offset, x.data.len())?;
            self.memory.write(off, x.data)?;
        }
        if let Some(m) = m {
            self.set_meta(id, m)
        } else {
            self.changed(id)
        }
    }
    fn new_group(&mut self, id: ResourceId, _role: AllocationRole) -> Result<AllocationGroup> {
        self.resource(id)?;
        self.groups.push(id);
        AllocationGroup::from_words(id, [self.groups.len() as u64, 1])
    }
    fn alloc_in(&mut self, id: ResourceId, g: AllocationGroup, len: u64) -> Result<BlockId> {
        let w = g.to_words();
        if g != AllocationGroup::from_words(id, w)?
            || w[1] != 1
            || self.groups.get(w[0].wrapping_sub(1) as usize) != Some(&id)
        {
            return Err(Error::WrongOwner);
        }
        self.alloc(id, len)
    }
    fn trim_group(&mut self, id: ResourceId, g: AllocationGroup, _budget: usize) -> Result<usize> {
        self.resource(id)?;
        let w = g.to_words();
        if g != AllocationGroup::from_words(id, w)?
            || w[1] != 1
            || self.groups.get(w[0].wrapping_sub(1) as usize) != Some(&id)
        {
            return Err(Error::WrongOwner);
        }
        Ok(0)
    }
    fn write_block(&mut self, id: ResourceId, b: BlockId, o: u64, data: &[u8]) -> Result<()> {
        self.preflight(id)?;
        let off = self.range(id, b, o, data.len())?;
        self.memory.write(off, data)?;
        self.changed(id)
    }
    fn free(&mut self, id: ResourceId, b: BlockId) -> Result<()> {
        self.preflight(id)?;
        let e = self.entry(id, b)?;
        let c = e.capacity.trailing_zeros() as usize;
        self.memory
            .write(e.offset, &self.free_heads[c].to_le_bytes())?;
        self.free_heads[c] = e.offset;
        self.memory
            .write(b.offset * ENTRY, &Entry { generation: 0, ..e }.bytes())?;
        self.free_entries.push(b.offset);
        self.changed(id)
    }
    fn retire(&mut self, _: ResourceId) -> Result<()> {
        Err(Error::InvalidInput("graph lifecycle omitted"))
    }
    fn dispose(&mut self, _: ResourceId) -> Result<()> {
        Err(Error::InvalidInput("graph lifecycle omitted"))
    }
    fn reclaim_step(&mut self, _: usize) -> Result<usize> {
        Err(Error::InvalidInput("graph lifecycle omitted"))
    }
    fn retain(&mut self, _: ResourceId, _: ResourceId) -> Result<()> {
        Err(Error::InvalidInput("reference-bearing values omitted"))
    }
    fn release(&mut self, _: ResourceId, _: ResourceId) -> Result<()> {
        Err(Error::InvalidInput("reference-bearing values omitted"))
    }
}
