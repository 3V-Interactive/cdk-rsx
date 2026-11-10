pub mod memory;
use crate::api::{ReadOut, ReadReq};
use cdk_rsx_collections::hylix::{self, Blob};
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, binding = cdk_rsx_store::hylix::binding, view = View)]
pub(crate) struct Stable;

impl<A: Access> View<'_, A> {
    pub(crate) fn read(&self, request: ReadReq) -> Result<ReadOut> {
        assert!(request.len <= 65536, "bounded verification output");
        let data = self.memory.read()?;
        let Some(blob) = data.values.get(&request.request_id) else {
            return Ok(ReadOut::missing());
        };
        let mut bytes = vec![0; request.len as usize];
        blob.read_range(request.start as usize, &mut bytes);
        Ok(ReadOut {
            found: true,
            total: blob.len() as u64,
            data: bytes,
        })
    }
}

impl View<'_, Scope<'_>> {
    pub(crate) fn put_reader(
        &self,
        id: u64,
        len: usize,
        fill: impl FnMut(usize, &mut [u8]) -> cdk_rsx_engine_hylix::Result<()>,
    ) -> Result<()> {
        let mut data = self.memory.write()?;
        let mut scratch = [0; 4096];
        let next = Blob::from_reader(len, &mut scratch, fill);
        if let Some(old) = data.values.insert(id, next) {
            hylix::retire(old);
        }
        Ok(())
    }
    pub(crate) fn delete(&self, id: u64) -> Result<bool> {
        let mut data = self.memory.write()?;
        if let Some(old) = data.values.remove(&id) {
            hylix::retire(old);
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
