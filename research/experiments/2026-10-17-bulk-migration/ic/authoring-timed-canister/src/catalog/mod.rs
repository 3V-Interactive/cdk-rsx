//! Existing public ordered constructors; no SDK-private writer access.
use cdk_rsx_collections::{Map, Set};
use cdk_rsx_store::{
    Bindings, Error, Result,
    binding::{Access, Memory, MutAccess},
    codec::{BoundedBytes, to_bytes},
};
use core::ops::Bound;

pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Catalog {
    memory: Memory<Mem::Memory>,
}

pub fn scalar_value(key: u64, large: bool) -> u64 {
    key.wrapping_mul(3)
        .wrapping_add(7)
        .wrapping_add(if large { 1_000_003 } else { 0 })
}

pub fn payload_value(key: u64, large: bool) -> Result<BoundedBytes<4096>> {
    let len = if large {
        4096
    } else {
        [8, 17, 513, 2048, 3001][(key / 4 % 5) as usize]
    };
    let mut bytes: Vec<u8> = (0..len)
        .map(|i| key.wrapping_mul(17).wrapping_add(i as u64 * 29) as u8)
        .collect();
    bytes[..8].copy_from_slice(&key.to_le_bytes());
    BoundedBytes::try_from(bytes)
}

impl<A: Access> CatalogView<'_, A> {
    fn scalar_handle(&self, source: bool) -> Result<Map<u64, u64>> {
        let saved = self.memory.get()?;
        if source {
            Ok(saved.scalar)
        } else {
            saved.scalar_result.ok_or(Error::NotFound)
        }
    }
    fn payload_handle(&self, source: bool) -> Result<Map<u64, BoundedBytes<4096>>> {
        let saved = self.memory.get()?;
        if source {
            Ok(saved.payload)
        } else {
            saved.payload_result.ok_or(Error::NotFound)
        }
    }
    fn set_handle(&self, op: u8, source: bool) -> Result<Set<u64>> {
        let saved = self.memory.get()?;
        if source {
            match op {
                2..=5 => Ok(saved.left),
                6 => Ok(saved.right),
                _ => Err(Error::InvalidInput("set operation")),
            }
        } else {
            match op {
                2 => saved.set_copy,
                3 => saved.set_union,
                4 => saved.set_intersection,
                5 => saved.set_difference,
                _ => return Err(Error::InvalidInput("set operation")),
            }
            .ok_or(Error::NotFound)
        }
    }
    pub fn info(&self, op: u8) -> Result<(u64, Vec<u8>)> {
        let source = op & 128 != 0;
        let op = op & 127;
        match op {
            0 => {
                let handle = self.scalar_handle(source)?;
                Ok((
                    self.memory.scalar()?.bind(handle).len()?,
                    to_bytes(&handle)?,
                ))
            }
            1 => {
                let handle = self.payload_handle(source)?;
                Ok((
                    self.memory.payload()?.bind(handle).len()?,
                    to_bytes(&handle)?,
                ))
            }
            _ => {
                let handle = self.set_handle(op, source)?;
                Ok((self.memory.left()?.bind(handle).len()?, to_bytes(&handle)?))
            }
        }
    }
    pub fn dump(&self, op: u8) -> Result<Vec<u64>> {
        let source = op & 128 != 0;
        let op = op & 127;
        match op {
            0 => self
                .memory
                .scalar()?
                .bind(self.scalar_handle(source)?)
                .keys_range(Bound::Unbounded, Bound::Unbounded)?
                .collect(),
            1 => self
                .memory
                .payload()?
                .bind(self.payload_handle(source)?)
                .keys_range(Bound::Unbounded, Bound::Unbounded)?
                .collect(),
            _ => self
                .memory
                .left()?
                .bind(self.set_handle(op, source)?)
                .iter()?
                .collect(),
        }
    }
    pub fn read(&self, op: u8, key: u64) -> Result<(u64, u64, u64)> {
        let source = op & 128 != 0;
        let op = op & 127;
        Ok(match op {
            0 => match self
                .memory
                .scalar()?
                .bind(self.scalar_handle(source)?)
                .get(&key)?
            {
                Some(value) => (1, value, value),
                None => (0, 0, 0),
            },
            1 => match self
                .memory
                .payload()?
                .bind(self.payload_handle(source)?)
                .get(&key)?
            {
                Some(value) => (
                    1,
                    value.as_slice().len() as u64,
                    value.as_slice().iter().map(|v| u64::from(*v)).sum(),
                ),
                None => (0, 0, 0),
            },
            _ => {
                let found = self
                    .memory
                    .left()?
                    .bind(self.set_handle(op, source)?)
                    .contains(&key)?;
                (
                    u64::from(found),
                    u64::from(found),
                    if found { key } else { 0 },
                )
            }
        })
    }
    /// Full fresh-result oracle, before applying altered-value edit controls.
    pub fn verify(&self, op: u8) -> Result<Vec<u64>> {
        let source = op & 128 != 0;
        let op = op & 127;
        let (mut count, mut keys, mut bytes, mut sum) = (0u64, 0u64, 0u64, 0u64);
        match op {
            0 => {
                for row in self
                    .memory
                    .scalar()?
                    .bind(self.scalar_handle(source)?)
                    .iter()?
                {
                    let (key, value) = row?;
                    if value != scalar_value(key, false) {
                        return Err(Error::InvalidInput("scalar copy data"));
                    }
                    count += 1;
                    keys = keys.wrapping_add(key);
                    sum = sum.wrapping_add(value);
                }
            }
            1 => {
                for row in self
                    .memory
                    .payload()?
                    .bind(self.payload_handle(source)?)
                    .iter()?
                {
                    let (key, value) = row?;
                    if value.as_slice() != payload_value(key, false)?.as_slice() {
                        return Err(Error::InvalidInput("payload copy data"));
                    }
                    count += 1;
                    keys = keys.wrapping_add(key);
                    bytes += value.as_slice().len() as u64;
                    sum += value.as_slice().iter().map(|v| u64::from(*v)).sum::<u64>();
                }
            }
            _ => {
                for key in self
                    .memory
                    .left()?
                    .bind(self.set_handle(op, source)?)
                    .iter()?
                {
                    let key = key?;
                    count += 1;
                    keys = keys.wrapping_add(key);
                }
            }
        }
        Ok(vec![count, keys, bytes, sum])
    }
}

impl<A: MutAccess> CatalogView<'_, A> {
    pub fn seed(&self, start: u64, count: u64) -> Result<()> {
        let end = start
            .checked_add(count)
            .ok_or(Error::InvalidInput("seed overflow"))?;
        if count > 512 || end > 100_000 {
            return Err(Error::InvalidInput("seed bound"));
        }
        let scalar = self.memory.scalar()?;
        let payload = self.memory.payload()?;
        let left = self.memory.left()?;
        let right = self.memory.right()?;
        for i in (start..end).rev() {
            let key = i * 4;
            scalar.put(key, scalar_value(key, false))?;
            payload.put(key, payload_value(key, false)?)?;
            left.insert(key)?;
            right.insert(i * 6)?;
        }
        Ok(())
    }
    pub fn clear_result(&self, op: u8) -> Result<()> {
        let saved = self.memory.get()?;
        match op {
            0 if saved.scalar_result.is_some() => self.memory.set_scalar_result(None),
            1 if saved.payload_result.is_some() => self.memory.set_payload_result(None),
            0 | 1 => Ok(()),
            2 if saved.set_copy.is_some() => self.memory.set_set_copy(None),
            3 if saved.set_union.is_some() => self.memory.set_set_union(None),
            4 if saved.set_intersection.is_some() => self.memory.set_set_intersection(None),
            5 if saved.set_difference.is_some() => self.memory.set_set_difference(None),
            2..=5 => Ok(()),
            _ => Err(Error::InvalidInput("construction operation")),
        }
    }
    pub fn construct(&self, op: u8) -> Result<()> {
        match op {
            0 => {
                let result = self.memory.scalar()?.copied()?;
                self.memory.set_scalar_result(Some(result))
            }
            1 => {
                let result = self.memory.payload()?.copied()?;
                self.memory.set_payload_result(Some(result))
            }
            2..=5 => {
                let left = self.memory.left()?;
                let right = self.memory.right()?;
                let result = match op {
                    2 => left.copied()?,
                    3 => left.union(&right)?,
                    4 => left.intersection(&right)?,
                    5 => left.difference(&right)?,
                    _ => unreachable!(),
                };
                match op {
                    2 => self.memory.set_set_copy(Some(result)),
                    3 => self.memory.set_set_union(Some(result)),
                    4 => self.memory.set_set_intersection(Some(result)),
                    5 => self.memory.set_set_difference(Some(result)),
                    _ => unreachable!(),
                }
            }
            _ => Err(Error::InvalidInput("construction operation")),
        }
    }
    pub fn edit(&self, op: u8, remove: bool, key: u64, large: bool) -> Result<()> {
        match op {
            0 => {
                let map = self.memory.scalar()?.bind(self.scalar_handle(false)?);
                if remove {
                    if !map.remove(&key)? {
                        return Err(Error::NotFound);
                    }
                } else {
                    map.put(key, scalar_value(key, large))?;
                }
            }
            1 => {
                let map = self.memory.payload()?.bind(self.payload_handle(false)?);
                if remove {
                    if !map.remove(&key)? {
                        return Err(Error::NotFound);
                    }
                } else {
                    map.put(key, payload_value(key, large)?)?;
                }
            }
            2..=5 => {
                let set = self.memory.left()?.bind(self.set_handle(op, false)?);
                if remove {
                    if !set.remove(&key)? {
                        return Err(Error::NotFound);
                    }
                } else {
                    set.insert(key)?;
                }
            }
            _ => return Err(Error::InvalidInput("edit operation")),
        }
        Ok(())
    }
}
