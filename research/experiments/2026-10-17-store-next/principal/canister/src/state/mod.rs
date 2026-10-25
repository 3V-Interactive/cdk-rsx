pub mod memory;
use cdk_rsx_collections::map::Map;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::codec::{BoundedBytes, Principal};
use cdk_rsx_store::module::ModuleRef;
use cdk_rsx_store::{Bindings, Error, Result, Storage, StoreWrite};
use memory::current as Mem;

#[derive(Bindings)]
pub struct Service {
    memory: Memory<Mem::State>,
}

pub fn key(index: u64) -> Principal {
    Principal::from_slice(&index.to_be_bytes())
}

pub fn new(tx: &mut impl StoreWrite, stable: bool) -> Result<Mem::MemoryHandle> {
    let storage = if stable {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Mem::MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Mem::State {
                owner: Principal::management_canister(),
                writer: Principal::anonymous(),
                count: 7,
                summary: Mem::Summary {
                    note: BoundedBytes::new(vec![42; 4096])?,
                    total: 123,
                },
                principals: Map::new(tx)?,
                controls: Map::new(tx)?,
            })
        })?,
    })
}

impl<A: Access> ServiceView<'_, A> {
    pub fn read_many(&self, kind: u8, index: u64, count: u64) -> Result<u64> {
        let mut checksum = 0u64;
        for _ in 0..count {
            checksum = checksum.wrapping_add(self.read_case(kind, index)?);
        }
        Ok(checksum)
    }

    pub fn authorized(&self, caller: Principal) -> Result<bool> {
        Ok(caller == self.memory.owner()? || caller == self.memory.writer()?)
    }

    pub fn read_case(&self, kind: u8, index: u64) -> Result<u64> {
        Ok(match kind {
            0 => u64::from(self.authorized(Principal::management_canister())?),
            1 => u64::from(self.authorized(Principal::anonymous())?),
            2 => u64::from(self.authorized(key(999_999))?),
            3 => self
                .memory
                .principals()?
                .get(&key(index))?
                .unwrap_or(u64::MAX),
            4 => self.memory.controls()?.get(&index)?.unwrap_or(u64::MAX),
            5 => self.memory.count()?,
            6 => self.memory.summary()?.note.as_slice().len() as u64,
            _ => return Err(Error::InvalidInput("unknown read case")),
        })
    }

    pub fn snapshot(&self) -> Result<(Principal, Vec<u64>)> {
        let principals = self.memory.principals()?;
        let controls = self.memory.controls()?;
        let principal_sum = principals.iter()?.try_fold(0u64, |sum, item| {
            let (_, value) = item?;
            Ok::<_, Error>(sum.wrapping_add(value))
        })?;
        let control_sum = controls.iter()?.try_fold(0u64, |sum, item| {
            let (_, value) = item?;
            Ok::<_, Error>(sum.wrapping_add(value))
        })?;
        let summary = self.memory.summary()?;
        Ok((
            self.memory.owner()?,
            vec![
                self.memory.count()?,
                principals.len()?,
                controls.len()?,
                principal_sum,
                control_sum,
                summary.note.as_slice().len() as u64,
                summary.total,
            ],
        ))
    }
}

impl<A: MutAccess> ServiceView<'_, A> {
    pub fn prepare(&self, population: u64) -> Result<()> {
        let principals = self.memory.principals()?;
        let controls = self.memory.controls()?;
        assert!(principals.is_empty()? && controls.is_empty()?);
        for index in 0..population {
            principals.put(key(index), index * 3)?;
            controls.put(index, index * 3)?;
        }
        Ok(())
    }

    pub fn write_case(&self, kind: u8, index: u64, value: u64) -> Result<()> {
        match kind {
            0 => self.memory.set_owner(key(value)),
            1 => self.memory.principals()?.put(key(index), value),
            2 => self.memory.controls()?.put(index, value),
            3 => self.memory.set_count(value),
            4 => self.memory.principals()?.remove(&key(index)).map(|_| ()),
            5 => self.memory.controls()?.remove(&index).map(|_| ()),
            _ => Err(Error::InvalidInput("unknown write case")),
        }
    }
}
