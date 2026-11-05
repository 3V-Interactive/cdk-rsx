use super::*;
use crate::{Block, Storage, context};
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Event { Begin, Closure, Write(u64), Retire, Records, Finish, Finished, Discard, Return }
struct Image {
    bytes: [u8; 1536], reads: Cell<usize>, writes: usize,
    events: Rc<RefCell<Vec<Event>>>, fail: bool,
}
// One owned initialized byte image. The event observer owns no physical bytes.
// The failure scenario deliberately injects a partial provider error and relies
// on the actual caller's abort path; caught native panic is never a commit.
unsafe impl Memory for Image {
    fn len(&self) -> u64 { 1536 }
    fn grow_to(&mut self, n: u64) -> Result<()> { if n <= 1536 { Ok(()) } else { Err(Error::Bounds) } }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);
        self.reads.set(self.reads.get()+1); Ok(())
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        let output = self.bytes.get_mut(start..end).ok_or(Error::Bounds)?;
        self.writes += 1; self.events.borrow_mut().push(Event::Write(at));
        if self.fail && !input.is_empty() { output[0]=input[0]; return Err(Error::Bounds); }
        output.copy_from_slice(input); Ok(())
    }
}
fn working_config(retain_clean: bool, max_segments: usize) -> WorkingSet<Image> {
    WorkingSet::new(Image { bytes:[0;1536], reads:Cell::new(0), writes:0,
        events:Rc::new(RefCell::new(Vec::new())), fail:false },
        WorkingSetConfig { segment_bytes:512, max_segments, retain_clean }).unwrap()
}
fn working(retain_clean: bool) -> WorkingSet<Image> { working_config(retain_clean, 1) }
struct Frame { working: WorkingSet<Image>, reject_finish: bool }
impl Frame {
    fn fresh() -> Self { Self { working:working(true), reject_finish:false } }
    fn event(&self, e: Event) { self.working.memory.borrow().events.borrow_mut().push(e); }
}
// A transparent no-allocation Storage adapter over the REAL WorkingSet. It has
// one pre-admitted fixed block, exact bounds and no decoded allocator metadata.
// It does not stand in for Arena's slab/allocator publication algorithm.
impl Storage for Frame {
    fn frame_begin(&self,writable:bool)->Result<()> { self.event(Event::Begin); self.working.begin(writable) }
    fn frame_finish(&mut self)->Result<()> {
        self.event(Event::Finish);
        if self.reject_finish { return Err(Error::Bounds); }
        self.working.finish()?; self.event(Event::Finished); Ok(())
    }
    fn frame_discard(&self) { self.event(Event::Discard); self.working.discard(); }
    fn allocate(&mut self,_:u64)->Result<Block>{Err(Error::Bounds)}
    fn deallocate(&mut self,_:Block)->Result<()>{Err(Error::Bounds)}
    fn resize(&mut self,_:Block,_:u64)->Result<Block>{Err(Error::Bounds)}
    fn len(&self,b:Block)->Result<u64>{if b==crate::storage::fixture_block(){Ok(1536)}else{Err(Error::Bounds)}}
    fn read(&self,b:Block,at:u64,out:&mut[u8])->Result<()>{self.len(b)?;self.working.read(at,out)}
    fn write(&mut self,b:Block,at:u64,input:&[u8])->Result<()>{self.len(b)?;self.working.write(at,input)}
}

fn eviction_discard_query_and_clean_cache() {
    let mut ws=working(true);
    ws.begin(true).unwrap(); ws.write(8,&[0x31]).unwrap();
    let mut got=[0]; ws.read(8,&mut got).unwrap();
    assert_eq!(got,[0x31]); assert_eq!(ws.memory.borrow().writes,0);
    ws.write(520,&[0x47]).unwrap();
    assert_eq!(ws.memory.borrow().bytes[8],0x31);
    assert_eq!(ws.memory.borrow().bytes[520],0);
    assert_eq!(ws.memory.borrow().writes,1); // dirty eviction precedes finish
    ws.discard();
    assert_eq!(ws.memory.borrow().bytes[8],0x31); // discard did not undo it
    assert_eq!(ws.memory.borrow().bytes[520],0); // pending dirty cache was dropped
    ws.begin(false).unwrap();
    ws.read(8,&mut got).unwrap(); assert_eq!(got,[0x31]);
    ws.read(520,&mut got).unwrap(); assert_eq!(got,[0]);
    assert!(ws.write(8,&[3]).is_err());
    ws.discard(); assert_eq!(ws.memory.borrow().writes,1);

    ws.begin(true).unwrap(); ws.write(8,&[0x59]).unwrap(); ws.finish().unwrap();
    let reads=ws.memory.borrow().reads.get(); let writes=ws.memory.borrow().writes;
    assert!(!ws.active() && !ws.writable());
    assert!(ws.state.borrow().dirty.is_empty());
    ws.begin(false).unwrap(); ws.read(8,&mut got).unwrap(); assert_eq!(got,[0x59]);
    assert_eq!(ws.memory.borrow().reads.get(),reads); // retained clean hit
    ws.discard(); assert_eq!(ws.memory.borrow().writes,writes);
}
fn crossing_and_pinned_reads() {
    let mut ws=working(false);
    ws.begin(true).unwrap();
    ws.edit(511,2,|out|{out.copy_from_slice(&[0x61,0x73]);Err::<(),_>(Error::Bounds)}).unwrap_err();
    assert_eq!(ws.memory.borrow().bytes[511],0x61); // first segment already evicted
    assert_eq!(ws.memory.borrow().bytes[512],0);
    ws.finish().unwrap();
    let image=ws.into_memory();
    for n in 0..1536 { assert_eq!(image.bytes[n],if n==511{0x61}else if n==512{0x73}else{0}); }
    assert_eq!(image.writes,2);

    let ws=working(true); ws.begin(false).unwrap();
    ws.visit(0,8,|outer|{
        let saved=outer.as_ptr();
        ws.visit(512,8,|inner|{assert_eq!(inner,&[0;8]);Ok(())})?;
        assert_eq!(outer.as_ptr(),saved); assert_eq!(outer,&[0;8]); Ok(())
    }).unwrap();
    assert_eq!(ws.views.get(),0); assert_eq!(ws.memory.borrow().writes,0);
    ws.discard();
    let mut empty=working(false);empty.begin(true).unwrap();
    let mut called=false;
    empty.edit(1536,0,|bytes|{called=true;assert!(bytes.is_empty());Ok(())}).unwrap();
    empty.finish().unwrap(); assert!(called); assert_eq!(empty.memory.borrow().writes,0);
}
fn pinned_dirty_identity_moves_without_invalidating_its_view() {
    let mut ws=working_config(true,2);
    ws.begin(true).unwrap();ws.write(8,&[0x31]).unwrap();ws.write(520,&[0x47]).unwrap();
    ws.visit(512,16,|pinned|{
        assert_eq!(pinned[8],0x47);
        let mut third=[0];ws.read(1024,&mut third)?;
        assert_eq!(pinned[8],0x47); // dirty-position Cell moved; byte loan stayed pinned
        Ok(())
    }).unwrap();
    assert_eq!(ws.memory.borrow().writes,1);
    assert_eq!(ws.state.borrow().dirty.as_slice(),&[512]);
    assert_eq!(ws.state.borrow().segments.get(&512).unwrap().dirty_position.get(),0);
    ws.finish().unwrap();
    assert_eq!(ws.memory.borrow().writes,2);
    assert_eq!(ws.memory.borrow().bytes[8],0x31);assert_eq!(ws.memory.borrow().bytes[520],0x47);
}
fn returned_errors_and_early_write_trace() {
    for fail in [false,true] {
        let mut frame=Frame::fresh();
        let events=Rc::clone(&frame.working.memory.borrow().events);
        let returned=context::using(&mut frame,||{
            events.borrow_mut().push(Event::Closure);
            context::with_storage(|s|s.write(crate::storage::fixture_block(),8,&[0x31]))?;
            context::with_storage(|s|s.write(crate::storage::fixture_block(),520,&[0x47]))?;
            // Caller-supplied retirement/record-publication contract points.
            // This does not prove actual Store or Arena metadata publication.
            events.borrow_mut().push(Event::Retire);
            events.borrow_mut().push(Event::Records);
            if fail{Err(Error::Bounds)}else{Ok(17usize)}
        });
        events.borrow_mut().push(Event::Return);
        assert!(match returned{Ok(n)=>!fail&&n==17,Err(Error::Bounds)=>fail,Err(_)=>false});
        assert_eq!(*events.borrow(),vec![Event::Begin,Event::Closure,Event::Write(8),Event::Retire,
            Event::Records,Event::Finish,Event::Write(520),Event::Finished,Event::Return]);
        assert_eq!(frame.working.memory.borrow().bytes[8],0x31);
        assert_eq!(frame.working.memory.borrow().bytes[520],0x47);
        let writes=frame.working.memory.borrow().writes;
        context::using_read(&frame,||{
            let mut got=[0];
            context::with_storage_read(|s|s.read(crate::storage::fixture_block(),8,&mut got))?;
            assert_eq!(got,[0x31]);
            assert!(context::with_storage(|_|Ok(())).is_err());
            Ok(())
        }).unwrap();
        assert_eq!(frame.working.memory.borrow().writes,writes);
        assert_eq!(events.borrow().last(),Some(&Event::Discard));
    }
}
fn native_failure_is_not_rollback_and_guard_quarantine() {
    let mut frame=Frame::fresh(); frame.working.memory.borrow_mut().fail=true;
    let failed=catch_unwind(AssertUnwindSafe(||context::using(&mut frame,||{
        context::with_storage(|s|s.write(crate::storage::fixture_block(),8,&[0x31,0x47]))
    })));
    let payload=failed.expect_err("partial provider failure must abort");
    assert!(matches!(payload.downcast_ref::<Error>(),Some(Error::Bounds)));
    assert_eq!(frame.working.memory.borrow().bytes[8],0x31);
    assert_eq!(frame.working.memory.borrow().bytes[9],0);
    // Whole failed image is abandoned; no continuation from caught partial state.
    drop(frame);

    let mut frame=Frame::fresh(); frame.reject_finish=true;
    let failed=catch_unwind(AssertUnwindSafe(||context::using(&mut frame,||{
        context::with_storage(|s|s.write(crate::storage::fixture_block(),8,&[0x31]))?;
        context::with_storage(|s|s.write(crate::storage::fixture_block(),520,&[0x47]))
    })));
    let payload=failed.expect_err("returned finalization failure must abort before returning R");
    let message=payload.downcast_ref::<String>().map(String::as_str)
        .or_else(||payload.downcast_ref::<&'static str>().copied());
    assert_eq!(message,Some("Hylix frame finalization: Bounds"));
    assert_eq!(frame.working.memory.borrow().bytes[8],0x31); // earlier eviction remains
    assert_eq!(frame.working.memory.borrow().bytes[520],0); // pending buffer discarded
    assert!(!frame.working.active());
    drop(frame); // abandon this entire failed image too

    let mut frame=Frame::fresh(); let mut old=None;
    let failed=catch_unwind(AssertUnwindSafe(||context::using(&mut frame,||{
        old=Some(context::ContextLoan::new()?);Ok(())
    })));
    let payload=failed.expect_err("outstanding guard must abort before returning R");
    assert!(matches!(payload.downcast_ref::<Error>(),Some(Error::InvalidInput("Hylix context has live collection guards"))));
    assert!(old.as_ref().unwrap().check().is_err());
    let mut called=false;
    assert!(context::using(&mut frame,||{called=true;Ok(())}).is_err()); assert!(!called);
    // Restore the entire fixture image/cache before the native-only host hook.
    frame=Frame::fresh();unsafe{context::reset_context_after_rollback().unwrap();}
    context::using(&mut frame,||{
        let current=context::ContextLoan::new()?;
        assert!(old.as_ref().unwrap().check().is_err());
        drop(old.take());
        assert!(context::check_no_loans().is_err());
        drop(current);assert!(context::check_no_loans().is_ok());Ok(())
    }).unwrap();
}

pub fn run() {
    eviction_discard_query_and_clean_cache();
    crossing_and_pinned_reads();
    pinned_dirty_identity_moves_without_invalidating_its_view();
    returned_errors_and_early_write_trace();
    native_failure_is_not_rollback_and_guard_quarantine();
    println!("hylix_actual_publication_context_ok");
}
