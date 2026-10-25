pub mod memory;
use cdk_rsx_store::binding::Memory;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Codec, Result};
use map_bench_protocol::collections::{Action, Output, Request};
use memory::current as Mem;
type Id = cdk_rsx_collections::nodes::NodeId<u64>;
pub struct Prepared {
    pub request: Request,
    ids: Vec<Id>,
}
pub fn prepare(request: Request) -> Result<Prepared> {
    let ids = request
        .ids
        .iter()
        .map(|b| Id::decode(b))
        .collect::<Result<Vec<_>>>()?;
    Ok(Prepared { request, ids })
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
        self.memory.data()?.len()
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let r = &p.request;
        let data = self.memory.data()?;
        let mut out = Output::default();
        if r.action == Action::Scan {
            for (id, value) in data.scan(None, r.keys[0] as usize)? {
                let mut b = vec![];
                id.encode(&mut b)?;
                out.ids.push(b);
                out.values.push(Some(value));
            }
        } else {
            for id in &p.ids {
                out.values.push(data.get(*id)?);
            }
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
        let r = &p.request;
        let data = self.memory.data()?;
        let mut out = Output::default();
        if r.action == Action::Build || r.action == Action::Append {
            for k in &r.keys {
                let id = data.insert(*k)?;
                let mut b = vec![];
                id.encode(&mut b)?;
                out.ids.push(b);
            }
        } else {
            for (id, k) in p.ids.into_iter().zip(&r.keys) {
                if r.action == Action::Remove {
                    out.values.push(data.remove(id)?.then_some(*k));
                } else {
                    data.edit(id, |v| {
                        *v = *k + 1;
                        Ok(())
                    })?;
                }
            }
        }
        Ok(out)
    }
}

use map_bench_protocol::api::{self, Request as ApiRequest};

impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn api_read(&self, request: &ApiRequest) -> Result<api::Output> {
        let data = self.memory.data()?;
        let mut out = api::Output::default();
        match request.operation.as_str() {
            "len" => out.values.push(Some(data.len()?)),
            "is_empty" => out.values.push(Some(u64::from(data.is_empty()?))),
            "get" | "contains" => {
                for bytes in &request.ids {
                    let id = Id::decode(bytes)?;
                    let value = if request.operation == "get" {
                        data.get(id)?
                    } else {
                        Some(u64::from(data.contains(id)?))
                    };
                    out.checksum = api::checksum_step(out.checksum, value.unwrap_or(u64::MAX));
                    out.values.push(value);
                }
            }
            "scan" => {
                let after = request.ids.first().map(|b| Id::decode(b)).transpose()?;
                for (id, value) in data.scan(after, request.limit as usize)? {
                    let mut bytes = Vec::new();
                    id.encode(&mut bytes)?;
                    out.ids.push(bytes);
                    out.values.push(Some(value));
                    out.checksum = api::checksum_step(out.checksum, value);
                    out.next = Some(value);
                }
            }
            "iter" | "iter_from" | "iter_try_next" => {
                let after = request.ids.first().map(|b| Id::decode(b)).transpose()?;
                let mut iter = if request.operation == "iter_from" {
                    data.iter_from(after)?
                } else {
                    data.iter()?
                };
                let mut count = 0;
                if request.operation == "iter_try_next" {
                    while count < request.limit {
                        let Some((_, value)) = iter.try_next()? else {
                            break;
                        };
                        out.checksum = api::checksum_step(out.checksum, value);
                        count += 1;
                    }
                } else {
                    for entry in iter.take(request.limit as usize) {
                        let (_, value) = entry?;
                        out.checksum = api::checksum_step(out.checksum, value);
                        count += 1;
                    }
                }
                out.values.push(Some(count));
            }
            "ids" | "iter_ids" | "iter_try_next_id" | "ids_try_next" => {
                let mut count = 0;
                let mut encoded = Vec::with_capacity(Id::MAX_SIZE);
                let mut consume = |id: Id| -> Result<()> {
                    encoded.clear();
                    id.encode(&mut encoded)?;
                    for &byte in &encoded {
                        out.checksum = api::checksum_step(out.checksum, u64::from(byte));
                    }
                    count += 1;
                    Ok(())
                };
                if request.operation == "iter_try_next_id" {
                    let mut iter = data.iter()?;
                    for _ in 0..request.limit {
                        let Some(id) = iter.try_next_id()? else { break };
                        consume(id)?;
                    }
                } else {
                    let mut iter = if request.operation == "iter_ids" {
                        data.iter()?.ids()
                    } else {
                        data.ids()?
                    };
                    if request.operation == "ids_try_next" {
                        for _ in 0..request.limit {
                            let Some(id) = iter.try_next()? else { break };
                            consume(id)?;
                        }
                    } else {
                        for id in iter.take(request.limit as usize) {
                            consume(id?)?;
                        }
                    }
                }
                out.values.push(Some(count));
            }
            "scan_pages" => {
                if request.offset == 0 {
                    return Err(cdk_rsx_store::Error::InvalidInput("zero node page width"));
                }
                let mut after = request.ids.first().map(|b| Id::decode(b)).transpose()?;
                let mut count = 0;
                while count < request.limit {
                    let limit = request.offset.min(request.limit - count) as usize;
                    let page = data.scan(after, limit)?;
                    out.visited += 1;
                    if page.is_empty() {
                        break;
                    }
                    for (id, value) in page {
                        out.checksum = api::checksum_step(out.checksum, value);
                        out.next = Some(value);
                        after = Some(id);
                        count += 1;
                    }
                }
                out.values.push(Some(count));
            }
            _ => {
                return Err(cdk_rsx_store::Error::InvalidInput(
                    "unsupported NodeStore read",
                ));
            }
        }
        Ok(out)
    }
}

impl<A: MutAccess> BenchView<'_, A>
where
    A::Writer: Sized,
    A::Reader: Sized,
{
    pub fn api_write(&self, request: &ApiRequest) -> Result<api::Output> {
        let data = self.memory.data()?;
        let mut out = api::Output::default();
        match request.operation.as_str() {
            "insert" => {
                for &value in &request.keys {
                    let id = data.insert(value)?;
                    let mut bytes = Vec::new();
                    id.encode(&mut bytes)?;
                    out.ids.push(bytes);
                    out.values.push(Some(value));
                    out.checksum = api::checksum_step(out.checksum, value);
                }
            }
            "edit" => {
                if request.keys.len() != request.ids.len() {
                    return Err(cdk_rsx_store::Error::InvalidInput(
                        "node edit values/IDs differ",
                    ));
                }
                for (bytes, &replacement) in request.ids.iter().zip(&request.keys) {
                    let old = data.edit(Id::decode(bytes)?, |value| {
                        let old = *value;
                        *value = replacement;
                        Ok(old)
                    })?;
                    out.values.push(Some(old));
                    out.checksum = api::checksum_step(out.checksum, old);
                }
            }
            "remove" => {
                for bytes in &request.ids {
                    let removed = u64::from(data.remove(Id::decode(bytes)?)?);
                    out.values.push(Some(removed));
                    out.checksum = api::checksum_step(out.checksum, removed);
                }
            }
            _ => {
                return Err(cdk_rsx_store::Error::InvalidInput(
                    "unsupported NodeStore write",
                ));
            }
        }
        Ok(out)
    }
}
