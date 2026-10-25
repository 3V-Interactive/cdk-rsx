//! Persisted declaration metadata. Blocks belong to one migration resource;
//! completed dynamic entry declarations are freed without scanning old entries.
use super::*;
use crate::BlockId;

const ENGINE_KIND: u32 = 42;
const ENGINE_SCHEMA: u64 = 0x5550475241444532;
const HEADER: usize = 48;

#[derive(Clone, Copy)]
pub(super) struct Engine {
    pub id: ResourceId,
    aliases: Map<ResourceId, Alias>,
}
impl Engine {
    pub fn create(write: &mut dyn PlanningWrite) -> Result<Self> {
        let aliases = Map::new(write)?;
        write.supersede(aliases.id())?;
        let id = write.create(ENGINE_KIND, ENGINE_SCHEMA)?;
        write.retain(id, aliases.id())?;
        let block = write.alloc(id, HEADER as u64)?;
        let mut bytes = to_bytes(&aliases.id())?;
        bytes.resize(HEADER, 0);
        write.write_block(id, block, 0, &bytes)?;
        let mut meta = write.meta(id)?;
        meta.root = Some(block);
        meta.len = HEADER as u64;
        write.set_meta(id, meta)?;
        write.supersede(id)?;
        Ok(Self { id, aliases })
    }
    pub fn open(read: &dyn StoreRead, id: ResourceId) -> Result<Self> {
        let meta = read.meta(id)?;
        if meta.kind != ENGINE_KIND || meta.schema != ENGINE_SCHEMA || meta.len != HEADER as u64 {
            return Err(Error::Corrupt("upgrade engine kind/schema"));
        }
        let mut bytes = [0; HEADER];
        read.read_block(
            id,
            meta.root.ok_or(Error::Corrupt("upgrade engine root"))?,
            0,
            &mut bytes,
        )?;
        Ok(Self {
            id,
            aliases: Map::from_id(ResourceId::decode(&bytes[..32])?),
        })
    }
    pub fn alias(&self, read: &dyn StoreRead, source: ResourceId) -> Result<Option<Alias>> {
        self.aliases.get(read, &source)
    }
    pub fn set_alias(
        &self,
        write: &mut dyn StoreWrite,
        source: ResourceId,
        alias: Alias,
    ) -> Result<()> {
        self.aliases.put(write, source, alias)?;
        Ok(())
    }
    pub fn save_root(&self, write: &mut dyn StoreWrite, operations: &[Operation]) -> Result<()> {
        let head = self.save_operations(write, operations)?;
        let mut bytes = Vec::new();
        encode_block(head, &mut bytes)?;
        write.write_block(
            self.id,
            write
                .meta(self.id)?
                .root
                .ok_or(Error::Corrupt("upgrade engine root"))?,
            32,
            &bytes,
        )
    }
    pub fn root(&self, read: &dyn StoreRead) -> Result<Vec<Operation>> {
        let mut bytes = [0; 16];
        read.read_block(
            self.id,
            read.meta(self.id)?
                .root
                .ok_or(Error::Corrupt("upgrade engine root"))?,
            32,
            &mut bytes,
        )?;
        self.load_operations(read, decode_block(&bytes)?)
    }
    pub fn save_operations(
        &self,
        write: &mut dyn StoreWrite,
        operations: &[Operation],
    ) -> Result<Option<BlockId>> {
        let mut next = None;
        for operation in operations.iter().rev() {
            let mut bytes = Vec::new();
            encode_block(next, &mut bytes)?;
            operation.encode(&mut bytes)?;
            let block = write.alloc(self.id, bytes.len() as u64)?;
            write.write_block(self.id, block, 0, &bytes)?;
            next = Some(block);
        }
        Ok(next)
    }
    pub fn load_operations(
        &self,
        read: &dyn StoreRead,
        mut next: Option<BlockId>,
    ) -> Result<Vec<Operation>> {
        let mut operations = Vec::new();
        let mut seen = BTreeSet::new();
        while let Some(block) = next {
            if !seen.insert(block.offset) {
                return Err(Error::Corrupt("upgrade declaration loop"));
            }
            let length = read.block_len(self.id, block)?;
            if length < 16 {
                return Err(Error::Corrupt("upgrade declaration length"));
            }
            let mut bytes = vec![0; length as usize];
            read.read_block(self.id, block, 0, &mut bytes)?;
            next = decode_block(&bytes[..16])?;
            operations.push(Operation::decode(&bytes[16..])?);
        }
        Ok(operations)
    }
    pub fn free_operations(
        &self,
        write: &mut dyn StoreWrite,
        mut next: Option<BlockId>,
    ) -> Result<()> {
        while let Some(block) = next {
            let mut bytes = [0; 16];
            write.read_block(self.id, block, 0, &mut bytes)?;
            next = decode_block(&bytes)?;
            write.free(self.id, block)?;
        }
        Ok(())
    }
    pub fn new_frame(&self, write: &mut dyn StoreWrite) -> Result<BlockId> {
        let block = write.alloc(self.id, Frame::SIZE as u64)?;
        self.save_frame(write, block, &Frame::default())?;
        Ok(block)
    }
    pub fn frame(&self, read: &dyn StoreRead, block: BlockId) -> Result<Frame> {
        let mut bytes = vec![0; Frame::SIZE];
        read.read_block(self.id, block, 0, &mut bytes)?;
        Frame::decode(&bytes)
    }
    pub fn save_frame(
        &self,
        write: &mut dyn StoreWrite,
        block: BlockId,
        frame: &Frame,
    ) -> Result<()> {
        write.write_block(self.id, block, 0, &frame.encode()?)
    }
}

/// IDs in this map are construction addresses, deliberately not retaining edges.
#[derive(Clone, Copy)]
pub(super) struct Alias {
    pub kind: u64,
    pub source_schema: u64,
    pub target_schema: u64,
    pub target: ResourceId,
}
impl Codec for Alias {
    const SCHEMA: u64 = 0x555047414c494153;
    const MAX_SIZE: usize = 56;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.kind.encode(out)?;
        self.source_schema.encode(out)?;
        self.target_schema.encode(out)?;
        self.target.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::MAX_SIZE {
            return Err(Error::Corrupt("upgrade alias size"));
        }
        Ok(Self {
            kind: u64_at(bytes, 0),
            source_schema: u64_at(bytes, 8),
            target_schema: u64_at(bytes, 16),
            target: ResourceId::decode(&bytes[24..])?,
        })
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Operation {
    pub kind: u64,
    pub source: ResourceId,
    pub target: ResourceId,
    pub source_schema: u64,
    pub target_schema: u64,
    pub frame: Option<BlockId>,
    pub value: Vec<u8>,
    pub graph: BTreeMap<ResourceId, BTreeSet<ResourceId>>,
    pub required: BTreeSet<ResourceId>,
}
impl Operation {
    pub fn new(
        kind: u64,
        source: ResourceId,
        target: ResourceId,
        source_schema: u64,
        target_schema: u64,
    ) -> Self {
        Self {
            kind,
            source,
            target,
            source_schema,
            target_schema,
            frame: None,
            value: Vec::new(),
            graph: BTreeMap::new(),
            required: BTreeSet::new(),
        }
    }
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.kind.encode(out)?;
        self.source.encode(out)?;
        self.target.encode(out)?;
        self.source_schema.encode(out)?;
        self.target_schema.encode(out)?;
        encode_block(self.frame, out)?;
        (self.value.len() as u64).encode(out)?;
        out.extend_from_slice(&self.value);
        (self.graph.len() as u64).encode(out)?;
        for (id, children) in &self.graph {
            id.encode(out)?;
            encode_ids(children, out)?;
        }
        encode_ids(&self.required, out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let mut reader = Reader(bytes);
        let kind = reader.number()?;
        if !(1..=6).contains(&kind) {
            return Err(Error::Corrupt("upgrade declaration kind"));
        }
        let source = reader.id()?;
        let target = reader.id()?;
        let source_schema = reader.number()?;
        let target_schema = reader.number()?;
        let frame = decode_block(reader.take(16)?)?;
        let length = reader.number()? as usize;
        let value = reader.take(length)?.to_vec();
        let count = reader.number()?;
        let mut graph = BTreeMap::new();
        for _ in 0..count {
            let id = reader.id()?;
            graph.insert(id, reader.ids()?);
        }
        let required = reader.ids()?;
        if !reader.0.is_empty() {
            return Err(Error::Corrupt("upgrade declaration trailing bytes"));
        }
        Ok(Self {
            kind,
            source,
            target,
            source_schema,
            target_schema,
            frame,
            value,
            graph,
            required,
        })
    }
}
fn encode_ids(ids: &BTreeSet<ResourceId>, out: &mut Vec<u8>) -> Result<()> {
    (ids.len() as u64).encode(out)?;
    for id in ids {
        id.encode(out)?;
    }
    Ok(())
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        if size > self.0.len() {
            return Err(Error::Corrupt("upgrade declaration truncated"));
        }
        let (head, tail) = self.0.split_at(size);
        self.0 = tail;
        Ok(head)
    }
    fn number(&mut self) -> Result<u64> {
        u64::decode(self.take(8)?)
    }
    fn id(&mut self) -> Result<ResourceId> {
        ResourceId::decode(self.take(32)?)
    }
    fn ids(&mut self) -> Result<BTreeSet<ResourceId>> {
        let count = self.number()?;
        let mut ids = BTreeSet::new();
        for _ in 0..count {
            ids.insert(self.id()?);
        }
        Ok(ids)
    }
}
fn encode_block(id: Option<BlockId>, out: &mut Vec<u8>) -> Result<()> {
    id.map_or(0, |id| id.offset).encode(out)?;
    id.map_or(0, |id| id.incarnation).encode(out)
}
fn decode_block(bytes: &[u8]) -> Result<Option<BlockId>> {
    let offset = u64_at(bytes, 0);
    let incarnation = u64_at(bytes, 8);
    if offset == 0 {
        if incarnation != 0 {
            return Err(Error::Corrupt("upgrade null block"));
        }
        Ok(None)
    } else {
        Ok(Some(BlockId {
            offset,
            incarnation,
        }))
    }
}

#[derive(Default)]
pub(super) struct Frame {
    pub key: Option<Vec<u8>>,
    pub active: Option<Active>,
}
pub(super) struct Active {
    pub key: Vec<u8>,
    pub operations: Option<BlockId>,
    pub value: Option<BlockId>,
    pub task: usize,
}
impl Frame {
    const SIZE: usize = 56 + MAX_KEY_BYTES * 2;
    fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::with_capacity(Self::SIZE);
        (self.key.as_ref().map_or(u64::MAX, |key| key.len() as u64)).encode(&mut bytes)?;
        (self
            .active
            .as_ref()
            .map_or(u64::MAX, |active| active.key.len() as u64))
        .encode(&mut bytes)?;
        encode_block(
            self.active.as_ref().and_then(|active| active.operations),
            &mut bytes,
        )?;
        encode_block(
            self.active.as_ref().and_then(|active| active.value),
            &mut bytes,
        )?;
        (self.active.as_ref().map_or(0, |active| active.task) as u64).encode(&mut bytes)?;
        if let Some(key) = &self.key {
            if key.len() > MAX_KEY_BYTES {
                return Err(Error::InvalidInput("upgrade key exceeds cursor bound"));
            }
            bytes.extend_from_slice(key);
        }
        bytes.resize(56 + MAX_KEY_BYTES, 0);
        if let Some(active) = &self.active {
            if active.key.len() > MAX_KEY_BYTES {
                return Err(Error::InvalidInput("upgrade key exceeds cursor bound"));
            }
            bytes.extend_from_slice(&active.key);
        }
        bytes.resize(Self::SIZE, 0);
        Ok(bytes)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let previous = u64_at(bytes, 0);
        let current = u64_at(bytes, 8);
        let key = if previous == u64::MAX {
            None
        } else if previous <= MAX_KEY_BYTES as u64 {
            Some(bytes[56..56 + previous as usize].to_vec())
        } else {
            return Err(Error::Corrupt("upgrade key bound"));
        };
        let active = if current == u64::MAX {
            None
        } else if current <= MAX_KEY_BYTES as u64 {
            Some(Active {
                key: bytes[56 + MAX_KEY_BYTES..56 + MAX_KEY_BYTES + current as usize].to_vec(),
                operations: decode_block(&bytes[16..32])?,
                value: decode_block(&bytes[32..48])?,
                task: u64_at(bytes, 48) as usize,
            })
        } else {
            return Err(Error::Corrupt("upgrade active key bound"));
        };
        Ok(Self { key, active })
    }
}
