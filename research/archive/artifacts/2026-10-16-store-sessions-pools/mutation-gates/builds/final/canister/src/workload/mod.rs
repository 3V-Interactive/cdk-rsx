use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use rsx_mutation_gates_protocol::{Kind, Operation, value};
pub mod memory;
use memory::current as Mem;
#[derive(Bindings)]
pub struct Workload {
    memory: Memory<Mem::State>,
}
impl<A: Access> WorkloadView<'_, A>
where
    A::Reader: Sized,
{
    pub fn len(&self, kind: Kind) -> Result<u64> {
        match kind {
            Kind::Map => self.memory.map()?.len(),
            Kind::QueueDeque => self.memory.sequence()?.len(),
        }
    }
    pub fn read(&self, kind: Kind, keys: &[u64]) -> Result<Vec<Option<u64>>> {
        match kind {
            Kind::Map => {
                let map = self.memory.map()?;
                keys.iter().map(|key| map.get(key)).collect()
            }
            Kind::QueueDeque => {
                let seq = self.memory.sequence()?;
                keys.iter().map(|&key| seq.get(key)).collect()
            }
        }
    }
}
impl<A: MutAccess> WorkloadView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn apply(&self, kind: Kind, operation: Operation) -> Result<Vec<u64>> {
        match (kind, operation) {
            (Kind::Map, Operation::Insert(key)) => {
                self.memory.map()?.put(key, value(key))?;
                Ok(vec![])
            }
            (Kind::QueueDeque, Operation::Insert(key)) => {
                self.memory.sequence()?.push_back(key)?;
                Ok(vec![])
            }
            (Kind::QueueDeque, Operation::Pop) => {
                Ok(self.memory.sequence()?.pop_front()?.into_iter().collect())
            }
            (Kind::QueueDeque, Operation::Rotate(count)) => {
                let seq = self.memory.sequence()?;
                let mut popped = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    if let Some(value) = seq.pop_front()? {
                        seq.push_back(value)?;
                        popped.push(value);
                    }
                }
                Ok(popped)
            }
            _ => panic!("unsupported operation"),
        }
    }
    pub fn fill(&self, kind: Kind, from: u64, count: u64) -> Result<()> {
        match kind {
            Kind::Map => {
                let map = self.memory.map()?;
                for key in from..from + count {
                    map.put(key, value(key))?;
                }
            }
            Kind::QueueDeque => {
                let seq = self.memory.sequence()?;
                for key in from..from + count {
                    seq.push_back(key)?;
                }
            }
        }
        Ok(())
    }
    pub fn drain(&self, count: u64) -> Result<Vec<u64>> {
        let seq = self.memory.sequence()?;
        let mut out = Vec::with_capacity(count as usize);
        for _ in 0..count {
            if let Some(value) = seq.pop_front()? {
                out.push(value);
            }
        }
        Ok(out)
    }
}
