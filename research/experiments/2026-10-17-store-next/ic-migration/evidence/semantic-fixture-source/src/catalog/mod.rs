//! Typed owner operations; raw collection IDs are exposed only as fixture diagnostics.
use cdk_rsx_store::{binding::{Access, Memory, MutAccess}, codec::to_bytes, Bindings, Error, Result};
use std::ops::Bound;
use crate::{Info, Verified};
pub mod memory;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Catalog { memory: Memory<Mem::Memory> }

pub(crate) fn bytes(key: u64) -> [u8; 2048] {
    let mut b = [0u8; 2048];
    for (i, byte) in b.iter_mut().enumerate() { *byte = (key.wrapping_mul(31).wrapping_add(i as u64 * 13) & 255) as u8; }
    b[..8].copy_from_slice(&key.to_le_bytes());
    b
}
impl<A: Access> CatalogView<'_, A> {
    pub fn info(&self) -> Result<Info> {
        let saved = self.memory.get()?;
        Ok(Info { revision: crate::REVISION, startup_instructions: crate::root::startup_instructions(),
            scalar_len: self.memory.items()?.len()?, changed_len: self.memory.changed()?.len()?,
            kept_len: self.memory.kept()?.len()?, changed_id: to_bytes(&saved.changed)?, kept_id: to_bytes(&saved.kept)? })
    }
    pub fn verify(&self, kind: u8, start: u64, count: u64) -> Result<Verified> {
        let mut sum = 0u64;
        let mut byte_sum = 0u64;
        let mut seen = 0u64;
        let end = start.checked_add(count).ok_or(Error::InvalidInput("range overflow"))?;
        if kind == 0 {
            let view = self.memory.items()?;
            let mut cursor = view.range(Bound::Included(&(start * 2)), Bound::Excluded(&(end * 2)))?;
            while let Some((key, value)) = cursor.try_next()? {
                if key != (start + seen) * 2 || value != ((key * 3 + 7) as Mem::Scalar) {
                    return Err(Error::InvalidInput("scalar conversion mismatch"));
                }
                sum = sum.wrapping_add(value as u64);
                seen += 1;
            }
        } else if kind == 1 {
            let view = self.memory.changed()?;
            let mut cursor = view.range(Bound::Included(&start), Bound::Excluded(&end))?;
            while let Some((key, value)) = cursor.try_next()? {
                if key != start + seen || !Mem::check_payload(key, &value) {
                    return Err(Error::InvalidInput("payload conversion mismatch"));
                }
                #[cfg(not(feature = "revision-two"))]
                let bytes = &value;
                #[cfg(feature = "revision-two")]
                let bytes = &value.1;
                byte_sum += bytes.iter().map(|v| u64::from(*v)).sum::<u64>();
                sum += key;
                seen += 1;
            }
        } else {
            let view = self.memory.kept()?;
            let mut cursor = view.range(Bound::Included(&start), Bound::Excluded(&end))?;
            while let Some((key, value)) = cursor.try_next()? {
                if key != start + seen || value != bytes(key) { return Err(Error::InvalidInput("adopted payload mismatch")); }
                byte_sum += value.iter().map(|v| u64::from(*v)).sum::<u64>();
                sum += key;
                seen += 1;
            }
        }
        if seen != count { return Err(Error::InvalidInput("missing entry")); }
        Ok(Verified { entries: seen, payload_bytes: if kind == 0 { 0 } else { seen * 2048 }, value_sum: sum, byte_sum })
    }
    pub fn scalar(&self, key: u64) -> Result<Option<u64>> {
        Ok(self.memory.items()?.get(&key)?.map(|v| v as u64))
    }
    pub fn scalar_scan(&self, start: u64, count: u64) -> Result<(u64, u64)> {
        let map = self.memory.items()?;
        let mut cursor = map.range(Bound::Included(&start), Bound::Unbounded)?;
        let (mut seen, mut sum) = (0, 0);
        while seen < count {
            let Some((_, value)) = cursor.try_next()? else { break; };
            sum += value as u64;
            seen += 1;
        }
        Ok((seen, sum))
    }
}
impl<A: MutAccess> CatalogView<'_, A> {
    pub fn seed(&self, kind: u8, start: u64, count: u64) -> Result<()> {
        if kind == 0 { let map = self.memory.items()?; for index in start..start+count { let key = index * 2; map.put(key, (key * 3 + 7) as Mem::Scalar)?; } }
        else if kind == 1 { let map = self.memory.changed()?; for key in start..start+count { map.put(key, Mem::payload(key))?; } }
        else { let map = self.memory.kept()?; for key in start..start+count { map.put(key, bytes(key))?; } }
        Ok(())
    }
    pub fn scalar_write(&self, remove: bool, key: u64, value: u64) -> Result<()> {
        let map = self.memory.items()?;
        if remove { if !map.remove(&key)? { return Err(Error::NotFound); } }
        else { map.put(key, value as Mem::Scalar)?; }
        Ok(())
    }
}
