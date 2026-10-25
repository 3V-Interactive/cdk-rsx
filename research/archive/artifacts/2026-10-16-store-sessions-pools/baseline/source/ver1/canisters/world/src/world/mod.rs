//! A custom spatial index and ordinary records share the same owner and allocator.
//!
//! Typed IC entrypoints live in `lib.rs`; the root marker constructs this domain
//! API from the already validated root handle.
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{
    cell::Cell,
    spatial::{Rect, SearchCursor},
};
use cdk_rsx_store::{Bindings, Codec, Error, Result};

const MAX_ENTITIES: u64 = 512;

pub mod memory;
#[cfg(test)]
mod tests;
use memory::current as Mem;

#[derive(Bindings)]
pub struct World {
    memory: Memory<Mem::Root>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct EntityView {
    pub id: u64,
    pub name: String,
    pub area: (i64, i64, i64, i64),
    pub energy: u32,
}

/// Opaque traversal position. Any index mutation invalidates this cursor.
pub struct QueryCursor(SearchCursor);

impl QueryCursor {
    /// Bounded continuation bytes suitable for returning to a query caller.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.0.encode(&mut bytes)?;
        Ok(bytes)
    }

    /// Decode an untrusted continuation. `World::query` additionally checks the
    /// actual index identity, its revision and the query rectangle. Node reads
    /// enforce that every referenced allocation belongs to that index.
    ///
    /// Cursors are positions, not permissions: modifying one may skip or repeat
    /// public results, but cannot read other resources or change stored data.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > SearchCursor::MAX_SIZE {
            return Err(Error::InvalidInput("spatial cursor exceeds size limit"));
        }
        SearchCursor::decode(bytes).map(Self)
    }
}
pub struct QueryPage {
    pub entities: Vec<EntityView>,
    pub next: Option<QueryCursor>,
    pub visited_index_nodes: usize,
}

impl<A: MutAccess> WorldView<'_, A> {
    pub fn spawn(&self, id: u64, name: &str, area: Rect) -> Result<()> {
        let name = BoundedString::new(name)?;
        let mem = self.memory;
        let root = mem.get()?;
        let entities = mem.bind(root.entities);
        if entities.contains_key(&id)? {
            return Err(Error::AlreadyExists);
        }
        if entities.len()? >= MAX_ENTITIES {
            return Err(Error::Capacity);
        }
        let cell = mem.create(|tx| {
            Cell::new(
                tx,
                Mem::Entity {
                    name,
                    area,
                    energy: 100,
                },
            )
        })?;
        entities.put(id, cell)?;
        mem.bind(root.spatial).insert(area, id)
    }
    pub fn move_entity(&self, id: u64, area: Rect) -> Result<()> {
        let mem = self.memory;
        let root = mem.get()?;
        let cell = mem.bind(root.entities).get(&id)?.ok_or(Error::NotFound)?;
        let mut entity = mem.bind(cell).get()?;
        if !mem.bind(root.spatial).remove(entity.area, id)? {
            return Err(Error::Corrupt("entity is absent from its spatial index"));
        }
        mem.bind(root.spatial).insert(area, id)?;
        entity.area = area;
        mem.bind(cell).set(entity)
    }
    pub fn remove(&self, id: u64) -> Result<bool> {
        let mem = self.memory;
        let root = mem.get()?;
        let Some(cell) = mem.bind(root.entities).take(&id)? else {
            return Ok(false);
        };
        let entity = mem.bind(cell).get()?;
        if !mem.bind(root.spatial).remove(entity.area, id)? {
            return Err(Error::Corrupt("entity is absent from its spatial index"));
        }
        Ok(true)
    }
    pub fn reclaim(&self, budget: usize) -> Result<usize> {
        self.memory.reclaim(budget)
    }
}
impl<A: Access> WorldView<'_, A> {
    pub fn query(
        &self,
        area: Rect,
        limit: usize,
        node_budget: usize,
        cursor: Option<QueryCursor>,
    ) -> Result<QueryPage> {
        if limit == 0 || limit > 32 || node_budget == 0 || node_budget > 32 {
            return Err(Error::InvalidInput("query limits must be 1..=32"));
        }
        let mem = self.memory;
        let root = mem.get()?;
        let page =
            mem.bind(root.spatial)
                .search_page(area, limit, node_budget, cursor.map(|c| c.0))?;
        let mut entities = Vec::with_capacity(page.entries.len());
        for entry in page.entries {
            let cell = mem
                .bind(root.entities)
                .get(&entry.value)?
                .ok_or(Error::Corrupt("spatial index has no entity"))?;
            let e = mem.bind(cell).get()?;
            entities.push(EntityView {
                id: entry.value,
                name: e.name.into_string(),
                area: e.area.bounds(),
                energy: e.energy,
            });
        }
        Ok(QueryPage {
            entities,
            next: page.next.map(QueryCursor),
            visited_index_nodes: page.visited_nodes,
        })
    }
}
