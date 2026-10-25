//! Domain operations use scoped collection views; root only wires attachments.
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::{Bindings, Result};
use map_bench_protocol::collections::{Action, Output, Request};
mod api;
pub mod memory;
#[cfg(feature = "qualification")]
mod qualification;
use memory::current as Mem;
pub struct Prepared {
    pub request: map_bench_protocol::api::Request,
}
// Endpoint preparation runs before either instruction counter. Request adaptation
// is harness setup, not part of collection population or lookup cost.
pub fn prepare(request: Request) -> Result<Prepared> {
    let operation = match request.action {
        Action::Read | Action::Scan => "get",
        Action::Remove => "remove",
        _ => "insert",
    };
    Ok(Prepared {
        request: map_bench_protocol::api::Request {
            operation: operation.into(),
            keys: request.keys,
            bytes: request.bytes,
            ids: request.ids,
            ..Default::default()
        },
    })
}
#[derive(Bindings)]
pub struct Bench {
    memory: Memory<Mem::Memory>,
}
impl<A: Access> BenchView<'_, A>
where
    A::Reader: Sized,
{
    pub fn statistics(&self) -> Result<cdk_rsx_collections::bloom::BloomInfo> {
        self.memory.data()?.info()
    }
    pub fn read(&self, prepared: &Prepared) -> Result<Output> {
        let output = self.api_read(&prepared.request)?;
        Ok(Output {
            values: output.values,
            bytes: output.bytes,
            ids: output.ids,
            visited: output.visited,
        })
    }
}
impl<A: MutAccess> BenchView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn write(&self, prepared: Prepared) -> Result<Output> {
        let output = self.api_write(&prepared.request)?;
        Ok(Output {
            values: output.values,
            bytes: output.bytes,
            ids: output.ids,
            visited: output.visited,
        })
    }
}
