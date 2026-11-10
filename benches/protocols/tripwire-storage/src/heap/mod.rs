pub mod memory;
use crate::api::{ReadOut, ReadReq};
use cdk_rsx_collections::nyxus;
use cdk_rsx_store::{Access, Result, Scope};
use memory::current as Mem;

#[cdk_rsx::service(memory = Mem, view = View)]
pub(crate) struct Heap;

impl<A: Access> View<'_, A> {
    pub(crate) fn read(&self, request: ReadReq) -> Result<ReadOut> {
        assert!(request.len <= 65536, "bounded verification output");
        let data = self.memory.read()?;
        let Some(bytes) = data.values.get(&request.request_id) else {
            return Ok(ReadOut::missing());
        };
        let start = request.start as usize;
        let end = start
            .checked_add(request.len as usize)
            .expect("verification range");
        Ok(ReadOut {
            found: true,
            total: bytes.len() as u64,
            data: bytes.get(start..end).expect("stored byte range").to_vec(),
        })
    }
}

impl View<'_, Scope<'_>> {
    pub(crate) fn put(&self, id: u64, bytes: nyxus::Vec<u8>) -> Result<()> {
        self.memory.write()?.values.insert(id, bytes);
        Ok(())
    }
    pub(crate) fn delete(&self, id: u64) -> Result<bool> {
        Ok(self.memory.write()?.values.remove(&id).is_some())
    }
}
