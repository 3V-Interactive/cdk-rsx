use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result, Storage};
use map_insert_profile_protocol::{Request, Sample, Operation, checksum, ordinal};
pub mod memory;
use memory::current as Mem;

#[derive(Bindings)]
pub struct Bench { memory: Memory<Mem::Memory> }

impl<A: Access> BenchView<'_, A> {
    pub fn get(&self, key: &u64) -> Result<Option<u64>> { self.memory.entries()?.get(key) }
    pub fn len(&self) -> Result<u64> { self.memory.entries()?.len() }
    pub fn storage(&self) -> Result<Storage> { self.memory.entries()?.storage() }
    pub fn shape(&self, key: &u64) -> Result<(u64,u64,u64)> { self.memory.entries()?.profile_leaf_shape(key) }
}
impl<A: MutAccess> BenchView<'_, A> {
    pub fn put(&self, key: u64, value: u64) -> Result<()> { self.memory.entries()?.put(key, value) }
    pub fn probe(&self, request: &Request) -> Result<Sample> {
        let mut sample = Sample::default();
        if request.warm_read {
            let start = cdk_rsx::api::instruction_counter();
            let mut warm_checksum = 0;
            for key in &request.keys { warm_checksum = checksum(warm_checksum, self.get(key)?.unwrap_or(0)); }
            std::hint::black_box(warm_checksum);
            sample.warm_read = cdk_rsx::api::instruction_counter() - start;
            cdk_rsx_store::profile::start();
            cdk_rsx_store::profile_memory::start();
        }
        let start = cdk_rsx::api::instruction_counter();
        let operation_span = cdk_rsx_store::profile::Span::enter(cdk_rsx_store::profile::Phase::Operation);
        match request.operation {
            Operation::Empty => {},
            Operation::FieldOnly => { std::hint::black_box(self.memory.entries()?); },
            Operation::Len => { sample.checksum = self.len()?; },
            Operation::Get => for key in &request.keys {
                let value = self.get(key)?;
                sample.hits += u64::from(value.is_some());
                sample.checksum = checksum(sample.checksum, value.unwrap_or(0));
            },
            Operation::Insert => for key in &request.keys {
                self.put(*key, ordinal(*key))?;
                sample.checksum = checksum(sample.checksum, *key);
            },
        }
        drop(operation_span);
        sample.operation = cdk_rsx::api::instruction_counter() - start;
        sample.operations = request.keys.len() as u64;
        Ok(sample)
    }
}
