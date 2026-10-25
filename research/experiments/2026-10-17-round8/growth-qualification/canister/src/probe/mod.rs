//! Ordinary scoped collection operations. Selection happens before timed calls.
use cdk_rsx_collections::StableHash;
use cdk_rsx_collections::binding::HashMapView;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Error, Result, Storage};
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Probe {
    memory: Memory<Mem::Memory>,
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Ordinary,
    Directed,
    Interleaved(usize),
}
impl Kind {
    pub(crate) fn parse(kind: u8) -> Result<Self> {
        match kind {
            0 => Ok(Self::Ordinary),
            1 => Ok(Self::Directed),
            2..=9 => Ok(Self::Interleaved(usize::from(kind - 2))),
            _ => Err(Error::InvalidInput("map kind must be 0..9")),
        }
    }
}

// Three statically selected accessors share the same operation bodies. No raw
// Store access or persistent configuration is involved in selecting a map.
pub(crate) trait Select<A: Access>: Copy {
    type Key: StableHash + Eq;
    fn view(self, probe: &ProbeView<'_, A>) -> Result<HashMapView<Self::Key, u64, A>>;
    fn key(id: u64) -> Self::Key;
    fn id(key: Self::Key) -> u64;
}
#[derive(Clone, Copy)]
pub(crate) struct Ordinary;
#[derive(Clone, Copy)]
pub(crate) struct Directed;
#[derive(Clone, Copy)]
pub(crate) struct Interleaved(pub(crate) usize);

impl<A: Access> Select<A> for Ordinary {
    type Key = u64;
    fn view(self, probe: &ProbeView<'_, A>) -> Result<HashMapView<u64, u64, A>> {
        probe.memory.ordinary()
    }
    fn key(id: u64) -> u64 {
        id
    }
    fn id(key: u64) -> u64 {
        key
    }
}
impl<A: Access> Select<A> for Directed {
    type Key = Mem::Directed;
    fn view(self, probe: &ProbeView<'_, A>) -> Result<HashMapView<Self::Key, u64, A>> {
        probe.memory.directed()
    }
    fn key(id: u64) -> Self::Key {
        Mem::Directed { id }
    }
    fn id(key: Self::Key) -> u64 {
        key.id
    }
}
impl<A: Access> Select<A> for Interleaved {
    type Key = u64;
    fn view(self, probe: &ProbeView<'_, A>) -> Result<HashMapView<u64, u64, A>> {
        Ok(probe.memory.bind(probe.memory.interleaved()?[self.0]))
    }
    fn key(id: u64) -> u64 {
        id
    }
    fn id(key: u64) -> u64 {
        key
    }
}

impl<A: Access> ProbeView<'_, A> {
    pub(crate) fn lookup<S: Select<A>>(&self, select: S, key: u64) -> Result<Option<u64>> {
        select.view(self)?.get(&S::key(key))
    }

    pub(crate) fn check<S: Select<A>>(&self, select: S, keys: &[u64]) -> Result<Vec<Option<u64>>> {
        let map = select.view(self)?;
        keys.iter().map(|key| map.get(&S::key(*key))).collect()
    }

    pub(crate) fn first_keys<S: Select<A>>(&self, select: S, limit: u32) -> Result<Vec<u64>> {
        select
            .view(self)?
            .keys()?
            .take(limit as usize)
            .map(|key| key.map(S::id))
            .collect()
    }

    pub(crate) fn state<S: Select<A>>(&self, select: S) -> Result<(u64, bool, u64)> {
        let map = select.view(self)?;
        Ok((
            map.len()?,
            map.storage()? == Storage::Stable,
            map.expected_len()?,
        ))
    }

    pub(crate) fn get_many(&self, requests: &[(Kind, u64)]) -> Result<Vec<Option<u64>>> {
        // One ordinary projection per call for the eight attached handles.
        let interleaved = if requests
            .iter()
            .any(|(kind, _)| matches!(kind, Kind::Interleaved(_)))
        {
            Some(self.memory.interleaved()?)
        } else {
            None
        };
        requests
            .iter()
            .map(|(kind, key)| match kind {
                Kind::Ordinary => self.lookup(Ordinary, *key),
                Kind::Directed => self.lookup(Directed, *key),
                Kind::Interleaved(index) => self
                    .memory
                    .bind(interleaved.as_ref().unwrap()[*index])
                    .get(key),
            })
            .collect()
    }
}

impl<A: MutAccess> ProbeView<'_, A> {
    pub(crate) fn fill<S: Select<A>>(
        &self,
        select: S,
        start: u64,
        stride: u64,
        count: u32,
    ) -> Result<u64> {
        let map = select.view(self)?;
        for offset in 0..u64::from(count) {
            let key = start + offset * stride;
            map.put(S::key(key), key)?;
        }
        Ok(u64::from(count))
    }

    pub(crate) fn fill_interleaved(&self, start: u64, count: u32) -> Result<u64> {
        let maps = self.memory.interleaved()?.map(|map| self.memory.bind(map));
        for global in start..start + u64::from(count) {
            let key = global / 8;
            maps[(global % 8) as usize].put(key, key)?;
        }
        Ok(u64::from(count))
    }

    pub(crate) fn put<S: Select<A>>(&self, select: S, key: u64, value: u64) -> Result<bool> {
        select.view(self)?.insert(S::key(key), value)
    }

    pub(crate) fn clear<S: Select<A>>(&self, select: S, budget: u32) -> Result<u64> {
        Ok(select.view(self)?.clear(budget as usize)? as u64)
    }

    pub(crate) fn set_expected_len<S: Select<A>>(&self, select: S, value: u64) -> Result<()> {
        select.view(self)?.set_expected_len(value)
    }

    pub(crate) fn reclaim(&self) -> Result<u64> {
        Ok(self.memory.reclaim(1024)? as u64)
    }
}
