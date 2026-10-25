use crate::root::memory::current::Data;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Codec, Result};
use map_bench_protocol::collections::{Action, Output, Request};
type Id = cdk_rsx_store::collections::nodes::NodeId<u64>;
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
            for (id, value) in self.data().scan(None, r.keys[0] as usize)? {
                let mut b = vec![];
                id.encode(&mut b)?;
                out.ids.push(b);
                out.values.push(Some(value));
            }
        } else {
            for id in &p.ids {
                out.values.push(self.data().get(*id)?);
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
        if r.action == Action::Build || r.action == Action::Append {
            for k in &r.keys {
                let id = self.data().insert(*k)?;
                let mut b = vec![];
                id.encode(&mut b)?;
                out.ids.push(b);
            }
        } else {
            for (id, k) in p.ids.into_iter().zip(&r.keys) {
                if r.action == Action::Remove {
                    out.values.push(self.data().remove(id)?.then_some(*k));
                } else {
                    self.data().edit(id, |v| {
                        *v = *k + 1;
                        Ok(())
                    })?;
                }
            }
        }
        Ok(out)
    }
}
