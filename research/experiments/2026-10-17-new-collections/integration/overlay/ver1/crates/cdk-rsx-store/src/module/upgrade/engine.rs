//! Persisted declaration metadata. Blocks belong to one migration resource;
//! completed dynamic entry declarations are freed without scanning old entries.
use super::*;
use crate::BlockId;

const ENGINE_KIND: u32 = 42;
const ENGINE_SCHEMA: u64 = 0x5550475241444534;
const HEADER: usize = 32;
const ALIAS_NODE_SIZE: usize = 96;
const ALIAS_NODE_MAGIC: u64 = 0x525358414c490000;
const ALIAS_LEAF: u64 = 256;

#[derive(Clone, Copy)]
pub(super) struct Engine {
    pub id: ResourceId,
}
impl Engine {
    pub fn create(write: &mut dyn PlanningWrite) -> Result<Self> {
        let engine = Self::allocate(write)?;
        write.supersede(engine.id)?;
        Ok(engine)
    }
    fn allocate(write: &mut dyn StoreWrite) -> Result<Self> {
        let id = write.create(ENGINE_KIND, ENGINE_SCHEMA)?;
        let block = write.alloc(id, HEADER as u64)?;
        write.write_block(id, block, 0, &[0; HEADER])?;
        let mut meta = write.meta(id)?;
        meta.root = Some(block);
        meta.len = HEADER as u64;
        write.set_meta(id, meta)?;
        Ok(Self { id })
    }
    pub fn open(read: &dyn StoreRead, id: ResourceId) -> Result<Self> {
        let meta = read.meta(id)?;
        if meta.kind != ENGINE_KIND || meta.schema != ENGINE_SCHEMA || meta.len != HEADER as u64 {
            return Err(Error::Corrupt("upgrade engine kind/schema"));
        }
        let block = meta.root.ok_or(Error::Corrupt("upgrade engine root"))?;
        if read.block_len(id, block)? != HEADER as u64 {
            return Err(Error::Corrupt("upgrade engine header length"));
        }
        let mut bytes = [0; HEADER];
        read.read_block(id, block, 0, &mut bytes)?;
        decode_block(&bytes[..16])?;
        decode_block(&bytes[16..])?;
        Ok(Self { id })
    }
    fn header(&self, read: &dyn StoreRead) -> Result<BlockId> {
        read.meta(self.id)?
            .root
            .ok_or(Error::Corrupt("upgrade engine root"))
    }
    fn alias_root(&self, read: &dyn StoreRead) -> Result<Option<BlockId>> {
        let mut bytes = [0; 16];
        read.read_block(self.id, self.header(read)?, 0, &mut bytes)?;
        decode_block(&bytes)
    }
    fn alias_node(&self, read: &dyn StoreRead, block: BlockId) -> Result<AliasNode> {
        let mut bytes = [0; ALIAS_NODE_SIZE];
        read.read_block(self.id, block, 0, &mut bytes)?;
        AliasNode::decode(&bytes)
    }
    fn new_alias_node(&self, write: &mut dyn StoreWrite, node: AliasNode) -> Result<BlockId> {
        let bytes = node.encode()?;
        let block = write.alloc(self.id, ALIAS_NODE_SIZE as u64)?;
        write.write_block(self.id, block, 0, &bytes)?;
        Ok(block)
    }
    pub fn alias(&self, read: &dyn StoreRead, source: ResourceId) -> Result<Option<Alias>> {
        let mut key = [0; ResourceId::ENCODED_SIZE];
        source.encode_fixed(&mut key)?;
        let Some(mut block) = self.alias_root(read)? else {
            return Ok(None);
        };
        let mut minimum_bit = 0;
        loop {
            match self.alias_node(read, block)? {
                AliasNode::Leaf { key: stored, alias } => {
                    return Ok((stored == key).then_some(alias));
                }
                AliasNode::Branch { bit, children } => {
                    // Increasing discriminants both bound traversal and reject loops.
                    if bit < minimum_bit {
                        return Err(Error::Corrupt("upgrade alias branch order"));
                    }
                    minimum_bit = bit + 1;
                    block = children[key_bit(&key, bit)];
                }
            }
        }
    }
    pub fn set_alias(
        &self,
        write: &mut dyn StoreWrite,
        source: ResourceId,
        alias: Alias,
    ) -> Result<()> {
        let mut key = [0; ResourceId::ENCODED_SIZE];
        source.encode_fixed(&mut key)?;
        let Some(mut block) = self.alias_root(write)? else {
            let leaf = self.new_alias_node(write, AliasNode::Leaf { key, alias })?;
            return self.link_alias(write, None, leaf);
        };
        let mut path = Vec::new();
        let mut minimum_bit = 0;
        let stored = loop {
            match self.alias_node(write, block)? {
                AliasNode::Leaf { key: stored, .. } => break stored,
                AliasNode::Branch { bit, children } => {
                    if bit < minimum_bit {
                        return Err(Error::Corrupt("upgrade alias branch order"));
                    }
                    minimum_bit = bit + 1;
                    let direction = key_bit(&key, bit);
                    path.push((block, bit, direction));
                    block = children[direction];
                }
            }
        };
        if stored == key {
            return write.write_block(self.id, block, 40, &to_bytes(&alias)?);
        }
        let bit = key
            .iter()
            .zip(stored)
            .enumerate()
            .find_map(|(byte, (a, b))| {
                let different = a ^ b;
                (different != 0).then(|| byte * 8 + different.leading_zeros() as usize)
            })
            .ok_or(Error::Corrupt("upgrade alias duplicate key"))?;
        let insertion = path.partition_point(|(_, previous, _)| *previous < bit);
        let subtree = path.get(insertion).map_or(block, |(block, _, _)| *block);
        let parent = insertion.checked_sub(1).map(|index| {
            let (block, _, direction) = path[index];
            (block, direction)
        });
        let leaf = self.new_alias_node(write, AliasNode::Leaf { key, alias })?;
        let mut children = [subtree; 2];
        children[key_bit(&key, bit)] = leaf;
        let branch = self.new_alias_node(write, AliasNode::Branch { bit, children })?;
        self.link_alias(write, parent, branch)
    }
    fn link_alias(
        &self,
        write: &mut dyn StoreWrite,
        parent: Option<(BlockId, usize)>,
        child: BlockId,
    ) -> Result<()> {
        let (block, offset) = match parent {
            Some((block, direction)) => (block, 8 + direction as u64 * 16),
            None => (self.header(write)?, 0),
        };
        let mut bytes = Vec::with_capacity(16);
        encode_block(Some(child), &mut bytes)?;
        write.write_block(self.id, block, offset, &bytes)
    }
    pub fn save_root(&self, write: &mut dyn StoreWrite, operations: &[Operation]) -> Result<()> {
        let head = self.save_operations(write, operations)?;
        let mut bytes = Vec::new();
        encode_block(head, &mut bytes)?;
        write.write_block(self.id, self.header(write)?, 16, &bytes)
    }
    pub fn root(&self, read: &dyn StoreRead) -> Result<Vec<Operation>> {
        let mut bytes = [0; 16];
        read.read_block(self.id, self.header(read)?, 16, &mut bytes)?;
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
    pub fn new_frame<C: Codec>(&self, write: &mut dyn StoreWrite) -> Result<BlockId> {
        let block = write.alloc(self.id, Frame::size::<C>() as u64)?;
        self.save_frame::<C>(write, block, &Frame::default())?;
        Ok(block)
    }
    pub fn frame<C: Codec>(&self, read: &dyn StoreRead, block: BlockId) -> Result<Frame> {
        let size = Frame::size::<C>();
        if read.block_len(self.id, block)? != size as u64 {
            return Err(Error::Corrupt("upgrade frame extent"));
        }
        let mut bytes = vec![0; size];
        read.read_block(self.id, block, 0, &mut bytes)?;
        Frame::decode::<C>(&bytes)
    }
    pub fn save_frame<C: Codec>(
        &self,
        write: &mut dyn StoreWrite,
        block: BlockId,
        frame: &Frame,
    ) -> Result<()> {
        write.write_block(self.id, block, 0, &frame.encode::<C>()?)
    }
}

// A compressed binary radix index is private upgrade bookkeeping, not a user
// collection. Every block belongs to the engine and retires with it. Full
// qualified IDs are keys: neither a store namespace nor a serial can alias.
// The 256-bit key bounds paths even for adversarial insertion order; no hash,
// runtime collection registration, or separate persistent resource is involved.
enum AliasNode {
    Branch {
        bit: usize,
        children: [BlockId; 2],
    },
    Leaf {
        key: [u8; ResourceId::ENCODED_SIZE],
        alias: Alias,
    },
}
impl AliasNode {
    fn encode(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::with_capacity(ALIAS_NODE_SIZE);
        match self {
            Self::Branch { bit, children } => {
                (ALIAS_NODE_MAGIC | *bit as u64).encode(&mut bytes)?;
                for child in children {
                    encode_block(Some(*child), &mut bytes)?;
                }
            }
            Self::Leaf { key, alias } => {
                (ALIAS_NODE_MAGIC | ALIAS_LEAF).encode(&mut bytes)?;
                bytes.extend_from_slice(key);
                alias.encode(&mut bytes)?;
            }
        }
        bytes.resize(ALIAS_NODE_SIZE, 0);
        Ok(bytes)
    }
    fn decode(bytes: &[u8; ALIAS_NODE_SIZE]) -> Result<Self> {
        let tag = u64_at(bytes, 0);
        if tag == ALIAS_NODE_MAGIC | ALIAS_LEAF {
            return Ok(Self::Leaf {
                key: bytes[8..40].try_into().unwrap(),
                alias: Alias::decode(&bytes[40..])?,
            });
        }
        if tag & !255 != ALIAS_NODE_MAGIC {
            return Err(Error::Corrupt("upgrade alias node kind"));
        }
        let left = decode_block(&bytes[8..24])?.ok_or(Error::Corrupt("upgrade alias child"))?;
        let right = decode_block(&bytes[24..40])?.ok_or(Error::Corrupt("upgrade alias child"))?;
        if left == right {
            return Err(Error::Corrupt("upgrade alias duplicate child"));
        }
        Ok(Self::Branch {
            bit: (tag & 255) as usize,
            children: [left, right],
        })
    }
}
fn key_bit(key: &[u8; ResourceId::ENCODED_SIZE], bit: usize) -> usize {
    usize::from((key[bit / 8] >> (7 - bit % 8)) & 1)
}

/// IDs in this index are construction addresses, deliberately not retaining edges.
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
    pub cursor: Option<Vec<u8>>,
    pub active: Option<Active>,
}
pub(super) struct Active {
    pub cursor: Vec<u8>,
    pub operations: Option<BlockId>,
    pub value: Option<BlockId>,
    pub task: usize,
}
impl Frame {
    // Each conversion supplies its compiled cursor codec. Small keys keep small
    // frames; long keys require neither a global maximum nor saved layout metadata.
    pub(super) const fn size<C: Codec>() -> usize {
        let Some(cursors) = C::MAX_SIZE.checked_mul(2) else {
            panic!("upgrade collection frame size overflows");
        };
        let Some(size) = cursors.checked_add(56) else {
            panic!("upgrade collection frame size overflows");
        };
        assert!(
            size <= crate::storage::MAX_ALLOCATION as usize,
            "upgrade collection frame exceeds allocation capacity"
        );
        size
    }
    fn encode<C: Codec>(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::with_capacity(Self::size::<C>());
        (self
            .cursor
            .as_ref()
            .map_or(u64::MAX, |cursor| cursor.len() as u64))
        .encode(&mut bytes)?;
        (self
            .active
            .as_ref()
            .map_or(u64::MAX, |active| active.cursor.len() as u64))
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
        if let Some(cursor) = &self.cursor {
            if cursor.len() > C::MAX_SIZE {
                return Err(Error::InvalidInput("upgrade cursor exceeds cursor bound"));
            }
            bytes.extend_from_slice(cursor);
        }
        bytes.resize(56 + C::MAX_SIZE, 0);
        if let Some(active) = &self.active {
            if active.cursor.len() > C::MAX_SIZE {
                return Err(Error::InvalidInput("upgrade cursor exceeds cursor bound"));
            }
            bytes.extend_from_slice(&active.cursor);
        }
        bytes.resize(Self::size::<C>(), 0);
        Ok(bytes)
    }
    fn decode<C: Codec>(bytes: &[u8]) -> Result<Self> {
        let previous = u64_at(bytes, 0);
        let current = u64_at(bytes, 8);
        let cursor = if previous == u64::MAX {
            None
        } else if previous <= C::MAX_SIZE as u64 {
            Some(bytes[56..56 + previous as usize].to_vec())
        } else {
            return Err(Error::Corrupt("upgrade cursor bound"));
        };
        let active = if current == u64::MAX {
            None
        } else if current <= C::MAX_SIZE as u64 {
            Some(Active {
                cursor: bytes[56 + C::MAX_SIZE..56 + C::MAX_SIZE + current as usize].to_vec(),
                operations: decode_block(&bytes[16..32])?,
                value: decode_block(&bytes[32..48])?,
                task: u64_at(bytes, 48) as usize,
            })
        } else {
            return Err(Error::Corrupt("upgrade active cursor bound"));
        };
        Ok(Self { cursor, active })
    }
}

#[cfg(test)]
mod tests;
