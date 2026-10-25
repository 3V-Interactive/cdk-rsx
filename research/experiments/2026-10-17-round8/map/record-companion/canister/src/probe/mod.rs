pub mod memory;
use cdk_rsx_collections::binding::{MapView, NodeStoreView};
use cdk_rsx_collections::nodes::NodeId;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Codec, Error, Result};
use memory::current as Mem;

trait Record: Codec {
    fn new(key: u64) -> Self;
    fn checksum(&self) -> u64;
    fn increment(&mut self);
}
impl Record for Mem::Record8 {
    fn new(key: u64) -> Self {
        Self { value: key * 3 + 7 }
    }
    fn checksum(&self) -> u64 {
        self.value
    }
    fn increment(&mut self) {
        self.value += 1;
    }
}
impl Record for Mem::Record16 {
    fn new(key: u64) -> Self {
        Self {
            value: key * 3 + 7,
            extra: key * 5 + 11,
        }
    }
    fn checksum(&self) -> u64 {
        self.value.wrapping_add(self.extra)
    }
    fn increment(&mut self) {
        self.value += 1;
    }
}

pub enum Target {
    Map8,
    Map16,
    Nodes8(Option<NodeId<Mem::Record8>>),
    Nodes16(Option<NodeId<Mem::Record16>>),
}
pub fn prepare(kind: u8, width: u8, id: &[u8]) -> Result<Target> {
    Ok(match (kind, width) {
        (0, 8) => Target::Map8,
        (0, 16) => Target::Map16,
        (1, 8) => Target::Nodes8(if id.is_empty() {
            None
        } else {
            Some(NodeId::decode(id)?)
        }),
        (1, 16) => Target::Nodes16(if id.is_empty() {
            None
        } else {
            Some(NodeId::decode(id)?)
        }),
        _ => return Err(Error::InvalidInput("unknown record fixture")),
    })
}

#[derive(Bindings)]
pub struct Probe {
    memory: Memory<Mem::Memory>,
}

fn map_read<T: Record, A: Access>(
    data: MapView<u64, T, A>,
    op: u8,
    key: u64,
    limit: u64,
) -> Result<(u64, u64)> {
    if op == 0 {
        return Ok((1, data.get(&key)?.ok_or(Error::NotFound)?.checksum()));
    }
    let mut count = 0;
    let mut sum = 0u64;
    for entry in data.iter()?.take(limit as usize) {
        let (_, value) = entry?;
        sum = sum.wrapping_add(value.checksum());
        count += 1;
    }
    Ok((count, sum))
}
fn nodes_read<T: Record, A: Access>(
    data: NodeStoreView<T, A>,
    id: Option<NodeId<T>>,
    op: u8,
    limit: u64,
) -> Result<(u64, u64)> {
    if op == 0 {
        return Ok((
            1,
            data.get(id.ok_or(Error::NotFound)?)?
                .ok_or(Error::NotFound)?
                .checksum(),
        ));
    }
    let mut count = 0;
    let mut sum = 0u64;
    for entry in data.iter()?.take(limit as usize) {
        let (_, value) = entry?;
        sum = sum.wrapping_add(value.checksum());
        count += 1;
    }
    Ok((count, sum))
}
impl<A: Access> ProbeView<'_, A> {
    pub fn read(&self, target: &Target, op: u8, key: u64, limit: u64) -> Result<(u64, u64)> {
        match *target {
            Target::Map8 => map_read(self.memory.map8()?, op, key, limit),
            Target::Map16 => map_read(self.memory.map16()?, op, key, limit),
            Target::Nodes8(id) => nodes_read(self.memory.nodes8()?, id, op, limit),
            Target::Nodes16(id) => nodes_read(self.memory.nodes16()?, id, op, limit),
        }
    }
}
fn map_write<T: Record, A: MutAccess>(
    data: MapView<u64, T, A>,
    op: u8,
    key: u64,
    seed: u64,
) -> Result<(u64, u64)> {
    let old = if op == 1 {
        data.edit(&key, |value| {
            let old = value.checksum();
            value.increment();
            Ok(old)
        })?
        .ok_or(Error::NotFound)?
    } else {
        data.replace(key, T::new(seed))?
            .ok_or(Error::NotFound)?
            .checksum()
    };
    Ok((1, old))
}
fn nodes_write<T: Record, A: MutAccess>(
    data: NodeStoreView<T, A>,
    id: Option<NodeId<T>>,
    op: u8,
    seed: u64,
) -> Result<(u64, u64)> {
    let old = data.edit(id.ok_or(Error::NotFound)?, |value| {
        let old = value.checksum();
        if op == 1 {
            value.increment();
        } else {
            *value = T::new(seed);
        }
        Ok(old)
    })?;
    Ok((1, old))
}
fn map_populate<T: Record, A: MutAccess>(
    data: MapView<u64, T, A>,
    start: u64,
    end: u64,
) -> Result<Vec<u8>> {
    for key in start..end {
        data.put(key, T::new(key))?;
    }
    Ok(Vec::new())
}
fn nodes_populate<T: Record, A: MutAccess>(
    data: NodeStoreView<T, A>,
    start: u64,
    end: u64,
    target: u64,
) -> Result<Vec<u8>> {
    let mut selected = Vec::new();
    for key in start..end {
        let id = data.insert(T::new(key))?;
        if key == target {
            id.encode(&mut selected)?;
        }
    }
    Ok(selected)
}
impl<A: MutAccess> ProbeView<'_, A> {
    pub fn write(&self, target: &Target, op: u8, key: u64, seed: u64) -> Result<(u64, u64)> {
        match *target {
            Target::Map8 => map_write(self.memory.map8()?, op, key, seed),
            Target::Map16 => map_write(self.memory.map16()?, op, key, seed),
            Target::Nodes8(id) => nodes_write(self.memory.nodes8()?, id, op, seed),
            Target::Nodes16(id) => nodes_write(self.memory.nodes16()?, id, op, seed),
        }
    }
    pub fn populate(&self, target: &Target, start: u64, end: u64, middle: u64) -> Result<Vec<u8>> {
        match *target {
            Target::Map8 => map_populate(self.memory.map8()?, start, end),
            Target::Map16 => map_populate(self.memory.map16()?, start, end),
            Target::Nodes8(_) => nodes_populate(self.memory.nodes8()?, start, end, middle),
            Target::Nodes16(_) => nodes_populate(self.memory.nodes16()?, start, end, middle),
        }
    }
}
