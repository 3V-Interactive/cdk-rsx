pub mod memory;
use cdk_rsx_store::binding::Memory;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Result};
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
        self.memory.data()?.len()
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let r = &p.request;
        let data = self.memory.data()?;
        let mut out = Output::default();
        for k in &r.keys {
            let mut cursor = None;
            let mut found = None;
            loop {
                let page = data.search_page(point(*k), 8, 128, cursor)?;
                out.visited += page.visited_nodes as u64;
                if let Some(hit) = page.entries.first() {
                    assert_eq!(page.entries.len(), 1);
                    found = Some(hit.value);
                }
                cursor = page.next;
                if cursor.is_none() {
                    break;
                }
            }
            out.values.push(found);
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
        for k in &r.keys {
            if r.action == Action::Remove {
                out.values.push(data.remove(point(*k), *k)?.then_some(*k));
            } else {
                data.insert(point(*k), *k)?;
            }
        }
        Ok(out)
    }
}
fn point(k: u64) -> cdk_rsx_collections::spatial::Rect {
    cdk_rsx_collections::spatial::Rect::point((k % 1024) as i64, (k / 1024) as i64)
}

use map_bench_protocol::api::{self, Request as ApiRequest};

// Additive SplitMix64 contributions make the checksum independent of R-tree
// traversal order, while consuming every value without returning a whole tree.
fn spatial_hash(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}
fn query_rect(request: &ApiRequest) -> Result<cdk_rsx_collections::spatial::Rect> {
    let [min_x, min_y, max_x, max_y] = request.keys.as_slice() else {
        return Err(cdk_rsx_store::Error::InvalidInput(
            "R-tree needs four coordinates",
        ));
    };
    cdk_rsx_collections::spatial::Rect::new(
        *min_x as i64,
        *min_y as i64,
        *max_x as i64,
        *max_y as i64,
    )
}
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
            "search_page" | "search_pages" => {
                let query = query_rect(request)?;
                let mut cursor = None;
                let mut count = 0;
                loop {
                    let page = data.search_page(
                        query,
                        request.limit as usize,
                        request.offset as usize,
                        cursor,
                    )?;
                    out.visited += page.visited_nodes as u64;
                    for entry in page.entries {
                        out.checksum = out.checksum.wrapping_add(spatial_hash(entry.value));
                        count += 1;
                        if request.operation == "search_page" {
                            out.values.push(Some(entry.value));
                        }
                    }
                    cursor = page.next;
                    if request.operation == "search_page" || cursor.is_none() {
                        out.next = cursor.map(|_| 1);
                        break;
                    }
                }
                if request.operation == "search_pages" {
                    out.values.push(Some(count));
                }
            }
            _ => {
                return Err(cdk_rsx_store::Error::InvalidInput(
                    "unsupported R-tree read",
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
                    data.insert(point(value), value)?;
                    out.values.push(Some(value));
                    out.checksum = api::checksum_step(out.checksum, value);
                }
            }
            "remove" | "remove_with_budget" => {
                for &value in &request.keys {
                    let removed = if request.operation == "remove" {
                        data.remove(point(value), value)?
                    } else {
                        data.remove_with_budget(point(value), value, request.offset as usize)?
                    };
                    let removed = u64::from(removed);
                    out.values.push(Some(removed));
                    out.checksum = api::checksum_step(out.checksum, removed);
                }
            }
            _ => {
                return Err(cdk_rsx_store::Error::InvalidInput(
                    "unsupported R-tree write",
                ));
            }
        }
        Ok(out)
    }
}
