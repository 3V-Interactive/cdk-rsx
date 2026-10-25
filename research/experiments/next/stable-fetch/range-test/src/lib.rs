#[cfg(test)]
mod tests {
    use cdk_rsx_store::{Memory, VecMemory, HybridMemory, Store, OwnerId, StoreRead, StoreWrite, Storage, Result};
    use std::cell::Cell;
    struct Traced { bytes: VecMemory, max_read: Cell<usize> }
    impl Memory for Traced {
        fn len(&self)->u64 { self.bytes.len() }
        fn grow_to(&mut self,len:u64)->Result<()> { self.bytes.grow_to(len) }
        fn read(&self,offset:u64,out:&mut[u8])->Result<()> { self.max_read.set(self.max_read.get().max(out.len())); self.bytes.read(offset,out) }
        fn write(&mut self,offset:u64,bytes:&[u8])->Result<()> { self.bytes.write(offset,bytes) }
    }
    #[test]
    fn tiny_tail_read_of_large_allocation_does_not_fetch_the_prefix() -> Result<()> {
        let mut store = Store::format(HybridMemory::new(VecMemory::new(),Traced{bytes:VecMemory::new(),max_read:Cell::new(0)}))?;
        let owner=OwnerId(11); let size=1024*1024-96;
        let (resource,block)=store.write(owner,|w| w.with_storage(Storage::Stable,|w| {
            let resource=w.create(11,11)?; let block=w.alloc(resource,size)?;
            w.write_block(resource,block,size-8,&123u64.to_le_bytes())?; Ok((resource,block))
        }))?;
        store.memory().stable().max_read.set(0);
        store.read(owner,|r| { let mut out=[0;8]; r.read_block(resource,block,size-8,&mut out)?; assert_eq!(u64::from_le_bytes(out),123); Ok(()) })?;
        assert!(store.memory().stable().max_read.get()<=224,"tail fetch expanded to {} bytes",store.memory().stable().max_read.get());
        Ok(())
    }
}
