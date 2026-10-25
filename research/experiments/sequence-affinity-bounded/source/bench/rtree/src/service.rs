use crate::root::memory::current::Data;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use map_bench_protocol::collections::{Action, Output, Request};
pub struct Prepared {
    pub request: Request,
}
pub fn prepare(request: Request) -> Result<Prepared> {
    Ok(Prepared { request })
}
#[derive(Bindings)]
pub struct Bench {
    data: Data,
}
impl Bench {
    pub fn bind(data: Data) -> Self {
        Self { data }
    }
}
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn len(&self) -> Result<u64> {
        Ok(self.data().len()?)
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let r = &p.request;
        let mut out = Output::default();
        for k in &r.keys {
            let mut cursor = None;
            let mut found = None;
            loop {
                let page = self.data().search_page(point(*k), 8, 128, cursor)?;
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
        let mut out = Output::default();
        for k in &r.keys {
            if r.action == Action::Remove {
                out.values
                    .push(self.data().remove(point(*k), *k)?.then_some(*k));
            } else {
                self.data().insert(point(*k), *k)?;
            }
        }
        Ok(out)
    }
}
fn point(k: u64) -> cdk_rsx_store::collections::spatial::Rect {
    cdk_rsx_store::collections::spatial::Rect::point((k % 1024) as i64, (k / 1024) as i64)
}
