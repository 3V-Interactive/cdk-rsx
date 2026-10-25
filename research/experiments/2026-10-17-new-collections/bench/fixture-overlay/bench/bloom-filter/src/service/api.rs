//! Bloom results are approximate membership, never exact cardinality.
use super::BenchView;
use cdk_rsx_collections::bloom::{BloomConfig, BloomFilter};
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Error, Result};
use map_bench_protocol::api::{Output, Request};
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn api_read(&self, request: &Request) -> Result<Output> {
        let data = self.memory.data()?;
        let mut out = Output::default();
        match request.operation.as_str() {
            "get" => {
                for key in &request.keys {
                    out.values.push(data.contains(key)?.then_some(*key));
                }
            }
            "contains" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.contains(key)?)));
                }
            }
            "is_empty" => out.values.push(Some(u64::from(data.is_empty()?))),
            "capacity" => out.values.push(Some(data.capacity()?)),
            "info" => {
                let info = data.info()?;
                out.values.extend(
                    [
                        info.capacity,
                        info.bit_capacity,
                        info.set_bits,
                        u64::from(info.blocks),
                        info.seed,
                    ]
                    .map(Some),
                );
            }
            "scratch_info" => {
                let saved = self.memory.get()?.scratch.ok_or(Error::NotFound)?;
                let info = self.memory.bind(saved).info()?;
                out.values.extend(
                    [
                        info.capacity,
                        info.bit_capacity,
                        info.set_bits,
                        u64::from(info.blocks),
                        info.seed,
                    ]
                    .map(Some),
                );
            }
            "scratch" => {
                let saved = self.memory.get()?.scratch.ok_or(Error::NotFound)?;
                let scratch = self.memory.bind(saved);
                out.values
                    .extend([scratch.capacity()?, u64::from(scratch.is_empty()?)].map(Some));
            }
            _ => return Err(Error::InvalidInput("unknown BloomFilter read workload")),
        }
        Ok(out)
    }
}
impl<A: MutAccess> BenchView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn api_write(&self, request: &Request) -> Result<Output> {
        let data = self.memory.data()?;
        let mut out = Output::default();
        match request.operation.as_str() {
            "insert" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.insert(key)?)));
                }
            }
            "extend" => out
                .values
                .push(Some(data.extend(request.keys.iter().copied())?)),
            "clear" => data.clear()?,
            "new_empty" => {
                let capacity = data.capacity()?;
                let saved = self.memory.create(|tx| BloomFilter::new(tx, capacity))?;
                self.memory.set_scratch(Some(saved))?;
                out.values.push(Some(self.memory.bind(saved).capacity()?));
            }
            "with_config" => {
                let config =
                    BloomConfig::new(data.capacity()?, request.limit as u32, request.offset)?;
                let saved = self
                    .memory
                    .create(|tx| BloomFilter::with_config(tx, config))?;
                self.memory.set_scratch(Some(saved))?;
                out.values.push(Some(self.memory.bind(saved).capacity()?));
            }
            _ => return Err(Error::InvalidInput("unknown BloomFilter write workload")),
        }
        Ok(out)
    }
}
