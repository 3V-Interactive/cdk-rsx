use crate::root::memory::current::Data;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use map_bench_protocol::collections::{Action, Output, Request};
type Bytes = cdk_rsx_store::codec::BoundedBytes<262144>;
pub struct Prepared {
    pub request: Request,
    values: Vec<Bytes>,
}
pub fn prepare(request: Request) -> Result<Prepared> {
    assert!(request.keys.len() <= 32);
    let values = if request.action != Action::Read {
        assert_eq!(request.bytes.len(), 1);
        assert!(request.keys.iter().all(|n| *n <= 262144));
        request
            .keys
            .iter()
            .map(|n| {
                Bytes::new(
                    (0..*n)
                        .map(|i| {
                            (i.wrapping_mul(37) as u8)
                                .wrapping_add(11)
                                .wrapping_add(request.bytes[0])
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Result<Vec<_>>>()?
    } else {
        vec![]
    };
    Ok(Prepared { request, values })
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
        Ok(self.data().get()?.as_slice().len() as u64)
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let r = &p.request;
        let mut out = Output::default();
        if r.action == Action::Scan {
            assert_eq!(p.values.len(), 1);
            let value = self.data().get()?;
            assert_eq!(value.as_slice(), p.values[0].as_slice());
            out.values.push(Some(value.as_slice().len() as u64));
            return Ok(out);
        }
        for _ in &r.keys {
            let value = self.data().get()?;
            out.values.push(Some(value.as_slice().len() as u64));
            out.bytes = value.into_vec();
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
        let out = Output::default();
        for value in p.values {
            self.data().set(value)?;
        }
        Ok(out)
    }
}
