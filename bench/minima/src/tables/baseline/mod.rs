pub mod memory;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;
#[cdk_rsx::service(memory = Mem, binding = cdk_rsx_store::hylix::binding, view = View)]
pub(crate) struct Baseline;
impl<A: Access> View<'_, A> {
    pub(crate) fn get(&self, index: u64) -> Result<Option<u64>> {
        Ok(self.memory.read()?.map.get(&super::key(index)).map(|x| *x))
    }
    pub(crate) fn scan(&self, kind: u8, start: u64, count: u32) -> Result<(u64, u64)> {
        let data = self.memory.read()?;
        let mut checksum = 0u64;
        let mut found = 0;
        if kind == 5 {
            for (_, value) in data.map.range(super::key(start)..).take(count as usize) {
                checksum = checksum.wrapping_add(*value);
                found += 1;
            }
        } else {
            for index in start..(start + u64::from(count)).min(super::POPULATION) {
                if let Some(value) = data.values.get(index as usize) {
                    checksum = checksum.wrapping_add(*value);
                    found += 1;
                }
            }
        }
        Ok((checksum, found))
    }
    pub(crate) fn get_key(&self, key: u64) -> Result<Option<u64>> {
        Ok(self.memory.read()?.map.get(&key).map(|x| *x))
    }
    pub(crate) fn value(&self, index: u64) -> Result<Option<u64>> {
        Ok(self.memory.read()?.values.get(index as usize).map(|x| *x))
    }
    pub(crate) fn contains(&self, id: u64) -> Result<bool> {
        Ok(self.memory.read()?.set.contains(&id))
    }
}
impl View<'_, Scope<'_>> {
    pub(crate) fn seed(&self, start: u64, count: u32) -> Result<()> {
        let mut data = self.memory.write()?;
        for i in start..start + u64::from(count) {
            data.map.insert(super::key(i), super::value(i));
            data.values.push(super::value(i));
            data.set.insert(i * 2);
        }
        Ok(())
    }
    pub(crate) fn modify(&self, kind: u8, index: u64, value: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        if kind == 5 {
            data.map.insert(super::key(index), value);
        } else {
            *data.values.get_mut(index as usize).expect("seeded index") = value;
        }
        Ok(())
    }
    pub(crate) fn replace(&self, index: u64, value: u64) -> Result<()> {
        let mut data = self.memory.write()?;
        data.map.insert(super::key(index), value);
        *data.values.get_mut(index as usize).expect("seeded index") = value;
        Ok(())
    }
}
