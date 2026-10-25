pub mod memory;
use cdk_rsx_store::binding::Memory;
use cdk_rsx_store::binding::{Access, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use map_bench_protocol::collections::{Action, Output, Request};
use memory::current as Mem;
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
    memory: Memory<Mem::Memory>,
}
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn api_read(
        &self,
        request: &map_bench_protocol::api::Request,
    ) -> Result<map_bench_protocol::api::Output> {
        match request.operation.as_str() {
            "get" => Ok(byte_output(self.memory.data()?.get()?.as_slice())),
            _ => Err(cdk_rsx_store::Error::InvalidInput(
                "unknown Cell read operation",
            )),
        }
    }

    pub fn len(&self) -> Result<u64> {
        Ok(self.memory.data()?.get()?.as_slice().len() as u64)
    }
    pub fn read(&self, p: &Prepared) -> Result<Output> {
        let r = &p.request;
        let data = self.memory.data()?;
        let mut out = Output::default();
        if r.action == Action::Scan {
            assert_eq!(p.values.len(), 1);
            let value = data.get()?;
            assert_eq!(value.as_slice(), p.values[0].as_slice());
            out.values.push(Some(value.as_slice().len() as u64));
            return Ok(out);
        }
        for _ in &r.keys {
            let value = data.get()?;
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
    pub fn api_write(
        &self,
        request: &map_bench_protocol::api::Request,
    ) -> Result<map_bench_protocol::api::Output> {
        use map_bench_protocol::api::Output as ApiOutput;
        match request.operation.as_str() {
            "set" => {
                // This byte-to-owned-value copy is part of the application
                // operation and is deliberately inside the measured scope.
                self.memory.data()?.set(Bytes::new(&request.bytes)?)?;
                Ok(ApiOutput::default())
            }
            "replace" => {
                let old = self.memory.data()?.replace(Bytes::new(&request.bytes)?)?;
                Ok(byte_output(old.as_slice()))
            }
            "edit" => {
                let shift =
                    request
                        .bytes
                        .first()
                        .copied()
                        .ok_or(cdk_rsx_store::Error::InvalidInput(
                            "Cell edit requires a byte shift",
                        ))?;
                self.memory.data()?.edit(|value| {
                    let old = core::mem::replace(value, Bytes::try_from(Vec::new())?);
                    let mut bytes = old.into_vec();
                    for byte in &mut bytes {
                        *byte = byte.wrapping_add(shift);
                    }
                    *value = Bytes::try_from(bytes)?;
                    Ok(byte_output(value.as_slice()))
                })
            }
            _ => Err(cdk_rsx_store::Error::InvalidInput(
                "unknown Cell write operation",
            )),
        }
    }

    pub fn write(&self, p: Prepared) -> Result<Output> {
        let out = Output::default();
        let data = self.memory.data()?;
        for value in p.values {
            data.set(value)?;
        }
        Ok(out)
    }
}

fn byte_output(bytes: &[u8]) -> map_bench_protocol::api::Output {
    let mut output = map_bench_protocol::api::Output::default();
    output.values.push(Some(bytes.len() as u64));
    output.visited = bytes.len() as u64;
    for &byte in bytes {
        output.checksum = map_bench_protocol::api::checksum_step(output.checksum, byte.into());
    }
    output
}

pub fn diagnostics(tx: &impl cdk_rsx_store::StoreRead, memory: Mem::MemoryHandle) -> Result<serde_json::Value> {
    memory.inner.read(tx, |tx, saved| {
        let resource = saved.data.resource(); let meta = tx.meta(resource)?;
        let allocation = if let Some(block) = meta.root { Some((block.offset, tx.block_len(resource, block)?)) } else { None };
        Ok(serde_json::json!({"len":meta.len, "allocation":allocation}))
    })
}
