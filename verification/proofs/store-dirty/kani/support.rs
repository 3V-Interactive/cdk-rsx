struct Module;
// Fixed native test interpretation, not a retained ABI certificate. The actual
// descriptor layout/body and unique typed physical allocation remain present.
unsafe impl crate::NyxusData for Record<Row>{const __NYXUS_POLICY:[u8;32]=[19;32];}
unsafe impl crate::ModuleMemory for Module {
    type Data=Record<Row>;type Children=();const CONTRACT:[u8;32]=[23;32];
    fn physical_contract()->[u8;32]{[31;32]}
}
unsafe impl super::ModuleMemory for Module {type HylixData=Row;}
const KEY:MemoryKey<Module>=unsafe{MemoryKey::new()};
fn guard_miss(value:u8)->(bool,usize){
    let (directory,store)=backend::fixture_store(31);
    let cx=ManuallyDrop::new(scope::Context::fixture_new(&store));
    let mut image=Image::new();
    let edge=image.allocate(2).unwrap();image.write(edge,0,&[29,0]).unwrap();
    let block=image.allocate(2).unwrap();image.write(block,0,&[17,edge.offset() as u8]).unwrap();
    let neighbor=image.allocate(2).unwrap();image.write(neighbor,0,&[73,0]).unwrap();
    let owner=Box::new_in(PhysicalModule::<Module>{data:RefCell::new(Record{block,marker:PhantomData}),children:()},Nyxus);
    let (original,_)=Box::into_raw_with_allocator(owner);
    let id=store.insert::<Module>(original.expose_provenance()).unwrap();
    store.update(id,|slot|slot.state=backend::ROOT).unwrap();store.set_root(id);
    let reference=store.bind::<Module>(id).unwrap();
    cx.fixture_guard_boundary(|access|{
        let mut write=selected_write_in(reference,access,&KEY,&image)?;
        assert!(write.scalar==17 && write.edge==edge.offset() as u8 && image.reads.get()==1,"public write decodes the actual stable miss before editing");
        assert!(matches!(reference.read(access,&KEY),Err(Error::Borrowed)) && matches!(reference.write(access,&KEY),Err(Error::Borrowed)),"Hylix write retains the actual native mutable module loan");
        assert!(matches!(cx.records.take::<Row>(block),Err(Error::Borrowed)),"public write simultaneously retains its actual mutable snapshot borrow");
        write.scalar=value;drop(write);
        assert!(cx.records.fixture_dirty::<Row>(block) && unsafe{(*original).data.try_borrow_mut().is_ok()},"natural Write drop releases the native loan and leaves the edited snapshot dirty");
        let read=selected_read_in(reference,access,&KEY,&image)?;
        assert!(read.scalar==value && read.edge==edge.offset() as u8 && image.reads.get()==1,"public read reuses the exact edited decoded Box without a second decode");
        assert!(matches!(reference.write(access,&KEY),Err(Error::Borrowed)) && matches!(cx.records.take::<Row>(block),Err(Error::Borrowed)),"Hylix read retains both the native module and cached read loans");
        drop(read);
        let pin=reference.read(access,&KEY)?;
        let cached=cx.records.selected_get_in::<Row>(block,&image)?;
        cached.selected_flush_in(block,&mut image)?;
        assert!(!cached.dirty.get() && image.bytes[1]==[value,edge.offset() as u8],"actual dirty flush publishes the exact guarded edit and clears dirty once");
        assert!(image.bytes[0]==[29,0] && image.bytes[2]==[73,0] && image.live==[true,true,true,false] && image.retired==[0;4],"guarded editing and flush preserve nested ownership and exterior neighbor bytes");
        drop(pin);Ok(())
    }).unwrap();
    scope::assert_quiescent();let result=(cx.records.fixture_dirty::<Row>(block),image.reads.get());
    // The intact owner, descriptor, Context and snapshot remain at this supplied
    // boundary. No full frame/provider finish or final owner destruction claim.
    std::mem::forget(store);std::mem::forget(directory);result
}
