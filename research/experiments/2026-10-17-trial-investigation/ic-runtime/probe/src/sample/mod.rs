pub mod memory;
use cdk_rsx_store::{Bindings, Result, binding::{Access, MutAccess, Memory}};
use cdk_rsx_collections::blob::Blob;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Sample { memory: Memory<Mem::State> }
impl<A: Access> SampleView<'_, A> {
    pub fn ping(&self, value: u64) -> u64 { std::hint::black_box(value) }
    pub fn read_case(&self, case: u8, repeats: u16) -> Result<u64> {
        let mut sum = 0u64;
        if case == 5 {
            let entries = self.memory.entries()?;
            for _ in 0..repeats { sum += entries.get(&7)?.unwrap_or(0); }
            return Ok(sum);
        }
        for _ in 0..repeats {
            sum += match case {
                1 => self.ping(7),
                2 => self.memory.scalar()?,
                3 => { std::hint::black_box(self.memory.entries()?); 0 },
                4 => self.memory.entries()?.get(&7)?.unwrap_or(0),
                6 => self.memory.entries()?.get(&999)?.unwrap_or(0),
                7 => self.memory.get()?.scalar,
                _ => 0,
            };
        }
        Ok(sum)
    }
}
impl<A: MutAccess> SampleView<'_, A> {
    pub fn seed(&self) -> Result<()> {
        self.memory.set_scalar(7)?;
        for k in 0..32 { self.memory.entries()?.insert(k,k+100)?; }
        let blob = self.memory.create(|tx| Blob::new(tx, b"12345678"))?;
        self.memory.set_active(Some(blob))
    }
    pub fn reset(&self) -> Result<()> {
        self.memory.set_alias(None)?;
        for _ in 0..8 { self.memory.reclaim(256)?; }
        Ok(())
    }
    pub fn write_case(&self, case: u8) -> Result<u64> {
        match case {
            1 => Ok(self.ping(7)),
            2 => self.memory.scalar(),
            3 => { self.memory.set_scalar(7)?; Ok(7) },
            4 => { self.memory.entries()?.insert(7,107)?; Ok(107) },
            5 => { self.memory.set_alias(self.memory.active()?)?; Ok(1) },
            6 => { self.memory.set_alias(None)?; Ok(0) },
            7 => { let blob = self.memory.create(|tx| Blob::new(tx,b"12345678"))?; self.memory.set_alias(Some(blob))?; Ok(8) },
            8 => { self.memory.set_alias(None)?; Ok(0) },
            _ => Ok(0),
        }
    }
}
