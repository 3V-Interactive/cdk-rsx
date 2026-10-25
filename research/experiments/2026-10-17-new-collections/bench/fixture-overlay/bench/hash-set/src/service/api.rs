//! Timed public scoped hash operations. Host models verify logical results.
use super::BenchView;
use cdk_rsx_collections::HashSet;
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
            "len" => out.values.push(Some(data.len()?)),
            "is_empty" => out.values.push(Some(u64::from(data.is_empty()?))),
            "get" => {
                for key in &request.keys {
                    out.values.push(data.get(key)?);
                }
            }
            "contains" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.contains(key)?)));
                }
            }
            "iter" => {
                for item in data.iter()?.take(request.limit as usize) {
                    let key = item?;
                    out.checksum = out.checksum.wrapping_add(key);
                    out.visited += 1;
                }
            }

            "storage" => {
                let _ = data.storage()?;
                out.visited = 1;
            }
            "iter_prefix" => {
                for key in data.iter()?.take(request.limit as usize) {
                    out.values.push(Some(key?));
                }
            }
            "try_next" => {
                let mut cursor = data.iter()?;
                for _ in 0..request.limit {
                    let Some(key) = cursor.try_next()? else {
                        break;
                    };
                    out.checksum = out.checksum.wrapping_add(key);
                    out.visited += 1;
                }
            }
            "find" => out
                .values
                .push(data.find(|key| Ok(*key == request.offset))?),
            "any" => out
                .values
                .push(Some(u64::from(data.any(|key| Ok(*key == request.offset))?))),
            "all" => out
                .values
                .push(Some(u64::from(data.all(|key| Ok(*key < request.offset))?))),
            "for_each" => data.for_each(|key| {
                out.checksum = out.checksum.wrapping_add(key);
                out.visited += 1;
                Ok(())
            })?,
            "fold" => {
                return data.fold(Output::default(), |mut out, key| {
                    out.checksum = out.checksum.wrapping_add(key);
                    out.visited += 1;
                    Ok(out)
                });
            }
            "scratch" => {
                let saved = self.memory.get()?.scratch.ok_or(Error::NotFound)?;
                out.values.push(Some(self.memory.bind(saved).len()?));
            }
            _ => return Err(Error::InvalidInput("unknown HashSet read workload")),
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
                    out.values.push(Some(u64::from(data.insert(*key)?)));
                }
            }
            "extend" => out
                .values
                .push(Some(data.extend(request.keys.iter().copied())?)),
            "try_extend" => out
                .values
                .push(Some(data.try_extend(request.keys.iter().copied().map(Ok))?)),
            "remove" => {
                for key in &request.keys {
                    out.values.push(Some(u64::from(data.remove(key)?)));
                }
            }
            "take" => {
                for key in &request.keys {
                    out.values.push(data.take(key)?);
                }
            }
            "clear" => out
                .values
                .push(Some(data.clear(request.limit as usize)? as u64)),
            "new_empty" => {
                let saved = self.memory.create(|tx| HashSet::new(tx))?;
                self.memory.set_scratch(Some(saved))?;
                out.values.push(Some(self.memory.bind(saved).len()?));
            }
            _ => return Err(Error::InvalidInput("unknown HashSet write workload")),
        }
        Ok(out)
    }
}
