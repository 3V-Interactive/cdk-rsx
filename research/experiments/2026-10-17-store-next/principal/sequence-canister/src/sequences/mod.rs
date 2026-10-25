pub mod memory;
use cdk_rsx_collections::{
    log::AppendLog,
    sequence::{Deque, HistoryRing},
};
use cdk_rsx_store::{
    Bindings, Error, Result, Storage, StoreWrite,
    binding::{Access, Memory, MutAccess},
    codec::Principal,
    module::ModuleRef,
};
use memory::current as Mem;

#[derive(Bindings)]
pub struct Service {
    memory: Memory<Mem::State>,
}

fn key(value: u64) -> Principal {
    Principal::from_slice(&value.to_be_bytes())
}
fn number(value: Principal) -> u64 {
    u64::from_be_bytes(value.as_slice().try_into().unwrap())
}

pub fn new(tx: &mut impl StoreWrite, stable: bool, capacity: u64) -> Result<Mem::MemoryHandle> {
    assert!(matches!(capacity, 100 | 10_000));
    let storage = if stable {
        Storage::Stable
    } else {
        Storage::Retained
    };
    Ok(Mem::MemoryHandle {
        inner: ModuleRef::new_in(tx, storage, |tx| {
            Ok(Mem::State {
                principals: Deque::new(tx)?,
                principal_ring: HistoryRing::new(tx, capacity)?,
                principal_log: AppendLog::new(tx)?,
                controls: Deque::new(tx)?,
                control_ring: HistoryRing::new(tx, capacity)?,
                control_log: AppendLog::new(tx)?,
                scalar: 7,
            })
        })?,
    })
}

impl<A: Access> ServiceView<'_, A> {
    pub fn read_case(&self, kind: u8, index: u64, count: u64) -> Result<u64> {
        let mut sum = 0u64;
        match kind {
            0 => {
                let map = self.memory.principals()?;
                for _ in 0..count {
                    sum = sum.wrapping_add(number(map.get(index)?.unwrap()));
                }
            }
            1 => {
                let map = self.memory.principal_ring()?;
                for _ in 0..count {
                    sum = sum.wrapping_add(number(map.get(index)?.unwrap()));
                }
            }
            2 => {
                let map = self.memory.principal_log()?;
                for _ in 0..count {
                    sum = sum.wrapping_add(number(map.get(index)?.unwrap()));
                }
            }
            3 => {
                for value in self
                    .memory
                    .principals()?
                    .iter_from(index)?
                    .take(count as usize)
                {
                    sum = sum.wrapping_add(number(value?));
                }
            }
            4 => {
                for value in self
                    .memory
                    .principal_ring()?
                    .iter_from(index)?
                    .take(count as usize)
                {
                    sum = sum.wrapping_add(number(value?));
                }
            }
            5 => {
                for value in self
                    .memory
                    .principal_log()?
                    .iter_from(index)?
                    .take(count as usize)
                {
                    sum = sum.wrapping_add(number(value?));
                }
            }
            6 => {
                let map = self.memory.controls()?;
                for _ in 0..count {
                    sum = sum.wrapping_add(map.get(index)?.unwrap());
                }
            }
            7 => {
                let map = self.memory.control_ring()?;
                for _ in 0..count {
                    sum = sum.wrapping_add(map.get(index)?.unwrap());
                }
            }
            8 => {
                let map = self.memory.control_log()?;
                for _ in 0..count {
                    sum = sum.wrapping_add(map.get(index)?.unwrap());
                }
            }
            9 => {
                for value in self
                    .memory
                    .controls()?
                    .iter_from(index)?
                    .take(count as usize)
                {
                    sum = sum.wrapping_add(value?);
                }
            }
            10 => {
                for value in self
                    .memory
                    .control_ring()?
                    .iter_from(index)?
                    .take(count as usize)
                {
                    sum = sum.wrapping_add(value?);
                }
            }
            11 => {
                for value in self
                    .memory
                    .control_log()?
                    .iter_from(index)?
                    .take(count as usize)
                {
                    sum = sum.wrapping_add(value?);
                }
            }
            12 => {
                for _ in 0..count {
                    sum = sum.wrapping_add(self.memory.scalar()?);
                }
            }
            _ => return Err(Error::InvalidInput("unknown sequence read")),
        }
        Ok(sum)
    }
    pub fn snapshot(&self) -> Result<Vec<u64>> {
        Ok(vec![
            self.memory.principals()?.len()?,
            self.memory.principal_ring()?.len()?,
            self.memory.principal_ring()?.oldest_sequence()?,
            self.memory.principal_ring()?.next_sequence()?,
            self.memory.principal_log()?.len()?,
            self.memory.principal_log()?.next_position()?,
            self.memory.controls()?.len()?,
            self.memory.control_ring()?.len()?,
            self.memory.control_ring()?.oldest_sequence()?,
            self.memory.control_ring()?.next_sequence()?,
            self.memory.control_log()?.len()?,
            self.memory.control_log()?.next_position()?,
        ])
    }
}
impl<A: MutAccess> ServiceView<'_, A> {
    pub fn prepare(&self, from: u64, count: u64) -> Result<()> {
        for value in from..from + count {
            self.memory.principals()?.push_back(key(value))?;
            self.memory.principal_ring()?.push(key(value))?;
            self.memory.principal_log()?.append(key(value))?;
            self.memory.controls()?.push_back(value)?;
            self.memory.control_ring()?.push(value)?;
            self.memory.control_log()?.append(value)?;
        }
        Ok(())
    }
    pub fn write_case(&self, kind: u8, value: u64, count: u64) -> Result<u64> {
        let mut sum = 0u64;
        for index in 0..count {
            let value = value + index;
            let out = match kind {
                0 => {
                    self.memory.principals()?.push_back(key(value))?;
                    value
                }
                1 => number(self.memory.principals()?.pop_back()?.unwrap()),
                2 => {
                    self.memory.principals()?.push_front(key(value))?;
                    value
                }
                3 => number(self.memory.principals()?.pop_front()?.unwrap()),
                4 => self.memory.principal_ring()?.push(key(value))?,
                5 => self.memory.principal_log()?.append(key(value))?,
                6 => {
                    self.memory.controls()?.push_back(value)?;
                    value
                }
                7 => self.memory.controls()?.pop_back()?.unwrap(),
                8 => {
                    self.memory.controls()?.push_front(value)?;
                    value
                }
                9 => self.memory.controls()?.pop_front()?.unwrap(),
                10 => self.memory.control_ring()?.push(value)?,
                11 => self.memory.control_log()?.append(value)?,
                _ => return Err(Error::InvalidInput("unknown sequence write")),
            };
            sum = sum.wrapping_add(out);
        }
        Ok(sum)
    }
}
