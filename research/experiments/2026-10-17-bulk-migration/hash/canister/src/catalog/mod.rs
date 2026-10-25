pub mod memory;
use cdk_rsx_store::codec::to_bytes;
use cdk_rsx_store::{
    Bindings, Error, Result,
    binding::{Access, Memory, MutAccess},
};
use memory::current as Mem;
use memory::v1::{Collision, PureCollision};
#[derive(Bindings)]
pub struct Catalog {
    memory: Memory<Mem::State>,
}
pub fn payload(index: u64) -> Vec<u8> {
    let mut bytes =
        vec![(index % 251) as u8; [0, 1, 63, 64, 255, 512, 1024, 2048][index as usize % 8]];
    if cfg!(feature = "revision-two") {
        bytes.push(1);
    }
    bytes
}
#[cfg(feature = "revision-two")]
pub fn upgrade(
    cx: &mut cdk_rsx_store::module::UpgradeContext<'_>,
    old: memory::v1::MemoryHandle,
) -> Result<memory::v2::MemoryHandle> {
    use cdk_rsx_collections::UpgradeCollections;
    Ok(memory::v2::MemoryHandle {
        inner: cx.upgrade_module(old.inner, |cx, old| {
            Ok(memory::v2::State {
                fixed: cx.rebuild_hash_map(old.fixed, |v| Ok(u64::from(v) + 1))?,
                variable: cx.rebuild_hash_map(old.variable, |v| {
                    let mut bytes = v.as_slice().to_vec();
                    bytes.push(1);
                    Mem::Bytes::new(bytes)
                })?,
                collision: cx.rebuild_hash_map(old.collision, |v| Ok(u64::from(v) + 1))?,
                pure: cx.rebuild_hash_map(old.pure, |v| Ok(u64::from(v) + 1))?,
                references: cx.rebuild_hash_map(old.references, Ok)?,
                set: old.set,
                shared: old.shared,
                kind: old.kind,
                population: old.population,
            })
        })?,
    })
}
impl<A: Access> CatalogView<'_, A>
where
    A::Reader: Sized,
{
    pub fn info(&self) -> Result<crate::Info> {
        let saved = self.memory.get()?;
        let (kind, id, len) = match saved.kind {
            0 => (0, to_bytes(&saved.fixed)?, self.memory.fixed()?.len()?),
            1 => (
                1,
                to_bytes(&saved.variable)?,
                self.memory.variable()?.len()?,
            ),
            2 => (
                2,
                to_bytes(&saved.collision)?,
                self.memory.collision()?.len()?,
            ),
            3 => (
                3,
                to_bytes(&saved.references)?,
                self.memory.references()?.len()?,
            ),
            4 => (4, to_bytes(&saved.pure)?, self.memory.pure()?.len()?),
            5 => (5, to_bytes(&saved.set)?, self.memory.set()?.len()?),
            _ => return Err(Error::InvalidInput("kind")),
        };
        Ok(crate::Info {
            revision: crate::REVISION,
            kind,
            population: saved.population,
            len,
            map_id: id,
            shared_id: to_bytes(&saved.shared)?,
            startup_instructions: crate::root::startup(),
        })
    }
    pub fn read(&self, key: u64) -> Result<Vec<u64>> {
        Ok(match self.memory.kind()? {
            0 => self
                .memory
                .fixed()?
                .get(&key)?
                .map(|v| vec![1, u64::from(v)])
                .unwrap_or(vec![0, 0]),
            1 => self
                .memory
                .variable()?
                .get(&key)?
                .map(|v| {
                    vec![
                        1,
                        v.as_slice().len() as u64,
                        v.as_slice().iter().map(|b| u64::from(*b)).sum(),
                    ]
                })
                .unwrap_or(vec![0, 0, 0]),
            2 => self
                .memory
                .collision()?
                .get(&Collision { value: key })?
                .map(|v| vec![1, u64::from(v)])
                .unwrap_or(vec![0, 0]),
            3 => {
                let shared = self.memory.get()?.shared;
                match self.memory.references()?.get(&key)? {
                    Some(v) => vec![
                        1,
                        u64::from(v.resource_id() == shared.resource_id()),
                        self.memory.bind(v).len()?,
                    ],
                    None => vec![0, 0, 0],
                }
            }
            4 => self
                .memory
                .pure()?
                .get(&PureCollision { value: key })?
                .map(|v| vec![1, u64::from(v)])
                .unwrap_or(vec![0, 0]),
            5 => self
                .memory
                .set()?
                .get(&key)?
                .map(|v| vec![1, v])
                .unwrap_or(vec![0, 0]),
            _ => return Err(Error::InvalidInput("kind")),
        })
    }
    pub fn verify(&self, from: u64, count: u64) -> Result<u64> {
        for index in from..from + count {
            let key = index * 2;
            let actual = self.read(key)?;
            let expected = match self.memory.kind()? {
                0 | 2 | 4 => vec![1, index * 3 + u64::from(crate::REVISION == 2)],
                1 => {
                    let v = payload(index);
                    vec![1, v.len() as u64, v.iter().map(|b| u64::from(*b)).sum()]
                }
                3 => vec![1, 1, 64],
                5 => vec![1, key],
                _ => return Err(Error::InvalidInput("kind")),
            };
            assert_eq!(actual, expected);
        }
        Ok(count)
    }
    pub fn scan(&self, count: usize) -> Result<Vec<u64>> {
        let mut out = vec![0u64; 4];
        let kind = self.memory.kind()?;
        match kind {
            0 => {
                for item in self.memory.fixed()?.iter()?.take(count) {
                    let (k, v) = item?;
                    out[0] += 1;
                    out[1] += k;
                    out[2] += u64::from(v);
                }
            }
            1 => {
                for item in self.memory.variable()?.iter()?.take(count) {
                    let (k, v) = item?;
                    out[0] += 1;
                    out[1] += k;
                    out[2] += v.as_slice().len() as u64;
                    out[3] += v.as_slice().iter().map(|b| u64::from(*b)).sum::<u64>();
                }
            }
            2 => {
                for item in self.memory.collision()?.iter()?.take(count) {
                    let (k, v) = item?;
                    out[0] += 1;
                    out[1] += k.value;
                    out[2] += u64::from(v);
                }
            }
            3 => {
                let shared = self.memory.get()?.shared;
                for item in self.memory.references()?.iter()?.take(count) {
                    let (k, v) = item?;
                    out[0] += 1;
                    out[1] += k;
                    out[2] += u64::from(v.resource_id() == shared.resource_id());
                }
            }
            4 => {
                for item in self.memory.pure()?.iter()?.take(count) {
                    let (k, v) = item?;
                    out[0] += 1;
                    out[1] += k.value;
                    out[2] += u64::from(v);
                }
            }
            5 => {
                for item in self.memory.set()?.iter()?.take(count) {
                    let k = item?;
                    out[0] += 1;
                    out[1] += k;
                    out[2] += k;
                }
            }
            _ => return Err(Error::InvalidInput("kind")),
        }
        Ok(out)
    }
}
impl<A: MutAccess> CatalogView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn seed(&self, from: u64, count: u8) -> Result<u64> {
        match count {
            1 => self.seed_n::<1>(from),
            4 => self.seed_n::<4>(from),
            16 => self.seed_n::<16>(from),
            32 => self.seed_n::<32>(from),
            64 => self.seed_n::<64>(from),
            _ => Err(Error::InvalidInput("batch size")),
        }
    }
    fn seed_n<const N: usize>(&self, from: u64) -> Result<u64> {
        let added;
        match self.memory.kind()? {
            0 => {
                let data = self.memory.fixed()?;
                let rows = core::array::from_fn::<_, N, _>(|i| {
                    let n = from + i as u64;
                    (
                        n * 2,
                        (n * 3 + u64::from(crate::REVISION == 2))
                            .try_into()
                            .unwrap(),
                    )
                });
                #[cfg(all(feature = "revision-two", feature = "grouped"))]
                {
                    added = data.extend_batch(rows)?;
                }
                #[cfg(not(all(feature = "revision-two", feature = "grouped")))]
                {
                    added = data.extend(rows)?;
                }
            }
            1 => {
                let data = self.memory.variable()?;
                let rows = core::array::from_fn::<_, N, _>(|i| {
                    let n = from + i as u64;
                    (n * 2, Mem::Bytes::new(payload(n)).unwrap())
                });
                #[cfg(all(feature = "revision-two", feature = "grouped"))]
                {
                    added = data.extend_batch(rows)?;
                }
                #[cfg(not(all(feature = "revision-two", feature = "grouped")))]
                {
                    added = data.extend(rows)?;
                }
            }
            2 => {
                let data = self.memory.collision()?;
                let rows = core::array::from_fn::<_, N, _>(|i| {
                    let n = from + i as u64;
                    (
                        Collision { value: n * 2 },
                        (n * 3 + u64::from(crate::REVISION == 2))
                            .try_into()
                            .unwrap(),
                    )
                });
                #[cfg(all(feature = "revision-two", feature = "grouped"))]
                {
                    added = data.extend_batch(rows)?;
                }
                #[cfg(not(all(feature = "revision-two", feature = "grouped")))]
                {
                    added = data.extend(rows)?;
                }
            }
            3 => {
                let data = self.memory.references()?;
                let shared = self.memory.get()?.shared;
                let rows = core::array::from_fn::<_, N, _>(|i| ((from + i as u64) * 2, shared));
                #[cfg(all(feature = "revision-two", feature = "grouped"))]
                {
                    added = data.extend_batch(rows)?;
                }
                #[cfg(not(all(feature = "revision-two", feature = "grouped")))]
                {
                    added = data.extend(rows)?;
                }
            }
            4 => {
                let data = self.memory.pure()?;
                let rows = core::array::from_fn::<_, N, _>(|i| {
                    let n = from + i as u64;
                    (
                        PureCollision { value: n * 2 },
                        (n * 3 + u64::from(crate::REVISION == 2))
                            .try_into()
                            .unwrap(),
                    )
                });
                #[cfg(all(feature = "revision-two", feature = "grouped"))]
                {
                    added = data.extend_batch(rows)?;
                }
                #[cfg(not(all(feature = "revision-two", feature = "grouped")))]
                {
                    added = data.extend(rows)?;
                }
            }
            5 => {
                let data = self.memory.set()?;
                let rows = core::array::from_fn::<_, N, _>(|i| (from + i as u64) * 2);
                #[cfg(all(feature = "revision-two", feature = "grouped"))]
                {
                    added = data.extend_batch(rows)?;
                }
                #[cfg(not(all(feature = "revision-two", feature = "grouped")))]
                {
                    added = data.extend(rows)?;
                }
            }
            _ => return Err(Error::InvalidInput("kind")),
        }
        self.memory
            .set_population(self.memory.population()? + added)?;
        Ok(added)
    }
    pub fn write(&self, remove: bool, key: u64, value: u64) -> Result<()> {
        match self.memory.kind()? {
            0 => {
                if remove {
                    self.memory.fixed()?.remove(&key)?;
                } else {
                    self.memory.fixed()?.put(key, value.try_into().unwrap())?;
                }
            }
            1 => {
                if remove {
                    self.memory.variable()?.remove(&key)?;
                } else {
                    self.memory
                        .variable()?
                        .put(key, Mem::Bytes::new(vec![0xab; value as usize])?)?;
                }
            }
            2 => {
                if remove {
                    self.memory.collision()?.remove(&Collision { value: key })?;
                } else {
                    self.memory
                        .collision()?
                        .put(Collision { value: key }, value.try_into().unwrap())?;
                }
            }
            3 => {
                if remove {
                    self.memory.references()?.remove(&key)?;
                } else {
                    let shared = self.memory.get()?.shared;
                    self.memory.references()?.put(key, shared)?;
                }
            }
            4 => {
                if remove {
                    self.memory.pure()?.remove(&PureCollision { value: key })?;
                } else {
                    self.memory
                        .pure()?
                        .put(PureCollision { value: key }, value.try_into().unwrap())?;
                }
            }
            5 => {
                if remove {
                    self.memory.set()?.remove(&key)?;
                } else {
                    self.memory.set()?.insert(key)?;
                }
            }
            _ => return Err(Error::InvalidInput("kind")),
        }
        Ok(())
    }
}
