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
        if r.action == Action::Scan {
            out.values = self
                .data()
                .read_page(r.keys[0], r.keys[1] as usize)?
                .entries
                .into_iter()
                .map(Some)
                .collect();
        } else {
            for k in &r.keys {
                out.values.push(self.data().get(*k)?);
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
        let mut out = Output::default();
        if r.action == Action::Remove {
            let progress = self.data().prune_before(r.keys[0], r.keys[1] as usize)?;
            out.values.push(Some(progress.removed as u64));
        } else {
            for k in &r.keys {
                out.values.push(Some(self.data().append(*k)?));
            }
        }
        Ok(out)
    }
}
