pub mod memory;
#[path = "../../common/sequence_api.rs"]
mod sequence_api;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Error, Result};
use map_bench_protocol::api::{Output as ApiOutput, Request as ApiRequest};
use map_bench_protocol::collections::{Action, Output, Request};
use memory::current as Mem;
pub struct Prepared {
    pub request: Request,
}
pub fn prepare(request: Request) -> Result<Prepared> {
    Ok(Prepared { request })
}
#[derive(Bindings)]
pub struct Bench {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn len(&self) -> Result<u64> {
        Ok(self.memory.data()?.len()?)
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let data = self.memory.data()?;
        let r = &p.request;
        let mut out = Output::default();
        if r.action == Action::Scan {
            out.values = data
                .read_page(r.keys[0], r.keys[1] as usize)?
                .into_iter()
                .map(Some)
                .collect();
        } else {
            for k in &r.keys {
                out.values.push(data.get(*k)?);
            }
        }
        Ok(out)
    }

    pub fn api_read(&self, r: &ApiRequest) -> Result<ApiOutput> {
        let data = self.memory.data()?;
        let mut out = ApiOutput::default();
        match r.operation.as_str() {
            "len" => out.values.push(Some(data.len()?)),
            "is_empty" => out.values.push(Some(u64::from(data.is_empty()?))),
            "front" => out.values.push(data.front()?),
            "back" => out.values.push(data.back()?),
            "get" => {
                for key in &r.keys {
                    out.values.push(data.get(*key)?);
                }
            }
            "read_page" => {
                out.values = data
                    .read_page(r.offset, r.limit as usize)?
                    .into_iter()
                    .map(Some)
                    .collect();
            }
            _ if r.operation.starts_with("iter") => {
                let iter = if r.operation == "iter" {
                    data.iter()?
                } else {
                    data.iter_from(r.offset)?
                };
                return sequence_api::read(iter, r);
            }
            _ => return Err(Error::InvalidInput("unsupported deque read operation")),
        }
        Ok(out)
    }
}
impl<A: MutAccess> BenchView<'_, A>
where
    A::Writer: Sized,
    A::Reader: Sized,
{
    pub fn write(&self, p: Prepared) -> Result<Output> {
        let data = self.memory.data()?;
        let r = &p.request;
        let mut out = Output::default();
        for k in &r.keys {
            if r.action == Action::Remove {
                out.values.push(data.pop_front()?);
            } else {
                data.push_back(*k)?;
            }
        }
        Ok(out)
    }

    pub fn api_write(&self, r: &ApiRequest) -> Result<ApiOutput> {
        let data = self.memory.data()?;
        let mut out = ApiOutput::default();
        match r.operation.as_str() {
            "push_back" | "push_front" => {
                for key in &r.keys {
                    if r.operation == "push_front" {
                        data.push_front(*key)?;
                    } else {
                        data.push_back(*key)?;
                    }
                }
            }
            "pop_front" | "pop_back" => {
                for _ in 0..r.limit {
                    out.values.push(if r.operation == "pop_front" {
                        data.pop_front()?
                    } else {
                        data.pop_back()?
                    });
                }
            }
            "truncate_front" => out
                .values
                .push(Some(data.truncate_front(r.limit as usize)? as u64)),
            _ => return Err(Error::InvalidInput("unsupported deque write operation")),
        }
        Ok(out)
    }
}
