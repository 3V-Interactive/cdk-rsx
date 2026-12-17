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
// Select the continuation statically. A runtime flag left the flush
// assertions in Kani's non-flushing harnesses as unreachable obligations.
fn guard_miss(
    value: u8,
    after_guard: impl FnOnce(&scope::Context<'_>, &mut Image, Block, Block, u8) -> Result<()>,
) -> (bool, usize) {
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
        assert!(unsafe{(*original).data.try_borrow().is_err()},"public Write retains the actual original typed Record mutable loan");
        let decoded_borrowed=cx.records.fixture_with::<Row,_>(|row|!row.unborrowed());
        assert!(cx.fixture_loan_count()==1 && decoded_borrowed,"public Write retains both actual Context loan and decoded mutable borrow");
        write.scalar=value;drop(write);
        assert!(unsafe{(*original).data.try_borrow_mut().is_ok()} && cx.fixture_loan_count()==0,"natural Write drop releases its original native borrow and Context loan");
        let edited=cx.records.fixture_with::<Row,_>(|row|row.dirty.get() && row.value.borrow().scalar==value && row.value.borrow().edge==edge.offset() as u8);
        assert!(edited,"actual miss snapshot keeps the guarded scalar edit dirty and its nested owner unchanged");
        assert!(image.bytes[0]==[29,0] && image.bytes[1]==[17,edge.offset() as u8] && image.bytes[2]==[73,0] && image.live==[true,true,true,false] && image.retired==[0;4],"buffered guard mutation preserves stable bytes nested ownership and exterior neighbor");
        after_guard(&cx, &mut image, block, edge, value)
    }).unwrap();
    scope::assert_quiescent();let result=(cx.records.fixture_with::<Row,_>(|row|row.dirty.get()),image.reads.get());
    // The intact owner, descriptor, Context and snapshot remain at this supplied
    // boundary. No full frame/provider finish or final owner destruction claim.
    std::mem::forget(store);std::mem::forget(directory);result
}

fn keep_dirty(_: &scope::Context<'_>, _: &mut Image, _: Block, _: Block, _: u8) -> Result<()> {
    Ok(())
}

fn flush_after_guard(cx:&scope::Context<'_>,image:&mut Image,block:Block,edge:Block,value:u8)->Result<()> {
    let published=cx.records.fixture_with::<Row,_>(|row|row.selected_flush_in(block,image));published?;
    let repeated=cx.records.fixture_with::<Row,_>(|row|row.selected_flush_in(block,image));repeated?;
    assert!(image.bytes[1]==[value,edge.offset() as u8] && image.writes==4,"actual source flush publishes the guarded edit once and skips the clean retry");
    assert!(image.bytes[0]==[29,0] && image.bytes[2]==[73,0] && image.retired==[0;4],"joined guard flush preserves nested owner and exterior bytes");Ok(())
}
fn failing_miss_and_retry(value:u8) {
    let (directory,store)=backend::fixture_store(31);
    let cx=ManuallyDrop::new(scope::Context::fixture_new(&store));let mut image=Image::new();
    let edge=image.allocate(2).unwrap();image.write(edge,0,&[29,0]).unwrap();
    let block=image.allocate(2).unwrap();image.write(block,0,&[17,edge.offset() as u8]).unwrap();
    let neighbor=image.allocate(2).unwrap();image.write(neighbor,0,&[73,0]).unwrap();
    let owner=Box::new_in(PhysicalModule::<Module>{data:RefCell::new(Record{block,marker:PhantomData}),children:()},Nyxus);
    let (original,_)=Box::into_raw_with_allocator(owner);let id=store.insert::<Module>(original.expose_provenance()).unwrap();
    store.update(id,|slot|slot.state=backend::ROOT).unwrap();store.set_root(id);let reference=store.bind::<Module>(id).unwrap();
    image.read_fail.set(true);
    cx.fixture_guard_boundary(|access|{
        let refused=selected_write_in(reference,access,&KEY,&image);
        assert!(matches!(refused,Err(Error::Hylix)),"a real storage miss failure propagates from the public guard");
        assert!(cx.records.fixture_shape().0==0 && cx.fixture_loan_count()==0 && unsafe{(*original).data.try_borrow_mut().is_ok()},"failed miss publishes no snapshot and naturally releases both native borrow and Context loan");
        assert!(image.reads.get()==0 && image.bytes[1]==[17,edge.offset() as u8] && image.bytes[2]==[73,0],"refused read preserves supplied record and exterior bytes");
        image.read_fail.set(false);let mut write=selected_write_in(reference,access,&KEY,&image)?;
        assert!(write.scalar==17 && write.edge==edge.offset() as u8,"the same actual module can decode after a refused miss");
        write.scalar=value;drop(write);
        let edited=cx.records.fixture_with::<Row,_>(|row|row.dirty.get() && row.value.borrow().scalar==value);
        assert!(edited && image.reads.get()==1 && cx.fixture_loan_count()==0 && cx.records.fixture_shape().0==1,"successful retry publishes exactly one dirty snapshot and ends with no native loans");
        Ok(())
    }).unwrap();scope::assert_quiescent();std::mem::forget(store);std::mem::forget(directory);
}
