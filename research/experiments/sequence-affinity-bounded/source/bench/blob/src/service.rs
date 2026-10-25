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
    sealed: cdk_rsx_store::collections::blob::Blob,
}
impl Bench {
    pub fn bind(data: Data) -> Self {
        Self {
            sealed: cdk_rsx_store::collections::blob::Blob::from_resource(data.resource_id()),
            data,
        }
    }
}
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn len(&self) -> Result<u64> {
        Ok(self.data().stats()?.bytes)
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let r = &p.request;
        let mut out = Output::default();
        for pair in r.keys.chunks_exact(2) {
            let mut b = vec![0; pair[1] as usize];
            let n = self.sealed().read_range(pair[0], &mut b)?;
            b.truncate(n);
            out.bytes.extend(b);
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
        let out = Output::default();
        if r.action == Action::Seal {
            self.data().finish()?;
        } else {
            self.data().append(&r.bytes)?;
        }
        Ok(out)
    }
}
