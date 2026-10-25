use cdk_rsx_store::{Codec, HybridMemory, Memory, OwnerId, ResourceId, Result, Store, StoreId, StoreRead, StoreWrite, VecMemory};
use store_next_metadata_probe::kernel;
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
struct Trace { reads: Vec<(u64,usize)>, writes: Vec<(u64,usize)> }
struct Count { inner: VecMemory, trace: Rc<RefCell<Trace>> }
impl Memory for Count {
    fn fresh_store_id(&self) -> Result<StoreId> { Ok(StoreId::from_bytes([17;16])) }
    fn len(&self) -> u64 { self.inner.len() }
    fn grow_to(&mut self, n:u64) -> Result<()> { self.inner.grow_to(n) }
    fn read(&self, a:u64, b:&mut[u8]) -> Result<()> { self.trace.borrow_mut().reads.push((a,b.len())); self.inner.read(a,b) }
    fn write(&mut self, a:u64, b:&[u8]) -> Result<()> { self.trace.borrow_mut().writes.push((a,b.len())); self.inner.write(a,b) }
}
#[test]
fn descriptor_cache_trace_and_identical_image() -> Result<()> {
    for initial in [63,64] {
        for pinned in [0,5] {
            let trace=Rc::new(RefCell::new(Trace::default()));
            let mut s=Store::format(Count { inner:VecMemory::new(),trace:trace.clone() })?;
            let owner=OwnerId(77);
            let ids=s.write(owner, |w| (0..initial).map(|n|w.create(1000+n,1)).collect::<Result<Vec<_>>>())?;
            let mut order=vec![pinned]; order.extend((0..10).filter(|&n|n!=pinned));
            s.write(owner, |w| {
                for &i in &order { assert_eq!(w.meta(ids[i])?.kind,1000+i as u32); }
                *trace.borrow_mut()=Trace::default();
                w.create(9000,1)?;
                let created=std::mem::take(&mut *trace.borrow_mut());
                for &i in &order { assert_eq!(w.meta(ids[i])?.kind,1000+i as u32); }
                let reread=std::mem::take(&mut *trace.borrow_mut());
                let count=reread.reads.iter().filter(|&&(_,n)|n==240).count();
                let expected=if initial==64 && std::env::var("BASELINE").is_ok() {9}else{0};
                assert_eq!(count,expected);
                println!("metadata initial={initial} pinned={pinned} writes={} rereads={count}",created.writes.iter().filter(|&&(_,n)|n==240).count());
                Ok(())
            })?;
            // Reopening the exact bytes keeps all identities and liveness. A
            // deterministic namespace permits byte-for-byte baseline comparison.
            let image=s.into_memory().inner;
            let mut bytes=vec![0;image.len() as usize]; image.read(0,&mut bytes)?;
            if let Ok(dir)=std::env::var("IMAGE_DIR") { std::fs::write(format!("{dir}/meta-{initial}-{pinned}.bin"),&bytes).unwrap(); }
            let s=Store::open(image)?;
            s.read(owner,|r| {for (i,id) in ids.iter().enumerate(){assert_eq!(r.meta(*id)?.kind,1000+i as u32);} Ok(())})?;
        }
    }
    Ok(())
}

#[test]
fn mixed_map_insert_scan_reopen_clear_and_stale_identity() -> Result<()> {
    for tag in [8,16,17,30,32,33,64,110,111,112,128,200,512,1112,1512] {
        for wide in [false,true] {
            for stable in [false,true] {
                let mut s=Store::format(HybridMemory::new(VecMemory::new(),VecMemory::new()))?;
                let actor=store_next_metadata_probe::root::create(&mut s,())?;
                let id=kernel::map_new(&mut s,tag,wide,stable)?;
                assert_eq!(kernel::map_fill(&mut s,&id,tag,wide,0,513)?,513);
                let mut s=Store::open(s.into_memory())?;
                for rank in [0,1,31,32,255,256,512] {
                    assert_eq!(kernel::map_query(&s,&id,tag,wide,0,rank)?,rank+100);
                }
                assert_eq!(kernel::map_query(&s,&id,tag,wide,1,9999)?,0);
                assert_eq!(kernel::map_query(&s,&id,tag,wide,2,100)?,(100u64..132).map(|n|n+100).sum::<u64>());
                assert_eq!(kernel::map_query(&s,&id,tag,wide,3,500)?,13);
                assert_eq!(kernel::map_operation(&mut s,&id,tag,wide,5,100)?,513);
                assert_eq!(kernel::map_operation(&mut s,&id,tag,wide,7,100)?,1);
                assert_eq!(kernel::map_query(&s,&id,tag,wide,0,100)?,0);
                let mut removed=0;
                loop {let n=kernel::map_operation(&mut s,&id,tag,wide,6,0)?; removed+=n; if n<32{break;}}
                assert_eq!(removed,512);
                assert_eq!(kernel::map_query(&s,&id,tag,wide,3,0)?,0);
                assert_eq!(kernel::map_fill(&mut s,&id,tag,wide,0,10)?,10);
                let resource=ResourceId::decode(&id)?;
                let module=cdk_rsx_store::module::Module::<store_next_metadata_probe::root::memory::current::Memory>::open(&s)?;
                let owner=module.owner();
                module.update(&mut s,|_,memory|{memory.resources=Default::default();Ok(())})?;
                while s.stats()?.retired_resources!=0 { s.write(owner,|w|w.reclaim_step(4096))?; }
                assert_eq!(s.read(owner,|r|r.meta(resource)),Err(cdk_rsx_store::Error::StaleHandle));
                println!("map tag={tag} wide={wide} stable={stable} full_clear_refill=ok allocated={}",s.stats()?.allocated_bytes);
            }
        }
    }
    Ok(())
}
