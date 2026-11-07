// The supplied resource is one actual aligned class-0 span. Its whole owner
// splits into the released slot and two live complements. These private affine
// witnesses do not establish PageSource construction or a global ticket census.
use core::mem::MaybeUninit;
#[repr(C,align(256))]
struct LiveSpan {header:Slab,payload:[MaybeUninit<u8>;224]}
struct LiveCell<'a> {bytes:&'a mut [MaybeUninit<u8>]}
struct FreeCell<'a> {bytes:&'a mut [MaybeUninit<u8>]}
struct NoPages;
unsafe impl PageSource for NoPages {
    unsafe fn allocate_pages(&mut self,_:usize,_:usize)->Option<NonNull<u8>> {
        panic!("supplied existing-slab path cannot acquire provider pages")
    }
    unsafe fn release_pages(&mut self,_:NonNull<u8>,_:usize) {
        panic!("nonfinal slot path cannot return provider pages")
    }
}
impl<'a> LiveCell<'a> {
    fn release<const B:usize,const P:usize>(self,heap:&mut AllocatorHeap<B,P>,expected:*mut Slab)->FreeCell<'a> {
        let pointer=self.bytes.as_mut_ptr().cast::<u8>();
        #[cfg(kani)] {
            let selected=span_base(pointer,0).cast::<Slab>();
            assert!(selected==expected,"the actual pointer mask recovers this same supplied span header");
            let was_full=unsafe {heap.proof_release_prefix(selected,0)};
            assert!(unsafe {(*selected).live!=0},"the actual decrement establishes the nonfinal branch guard");
            unsafe {heap.proof_release_nonfinal_tail(pointer,selected,0,was_full)};
        }
        #[cfg(not(kani))]
        unsafe {heap.release(&mut NoPages,pointer,Layout::from_size_align(1,1).unwrap())};
        FreeCell {bytes:self.bytes}
    }
}
impl<'a> FreeCell<'a> {
    fn issue<const B:usize,const P:usize>(self,heap:&mut AllocatorHeap<B,P>,domain:usize)->LiveCell<'a> {
        #[cfg(kani)] let pointer={
            let selected=heap.partial[domain][0];
            assert!(!selected.is_null(),"the supplied existing partial head remains present");
            unsafe {heap.proof_partial_allocate(selected,0)}
        };
        #[cfg(not(kani))]
        let pointer=unsafe {heap.allocate(&mut NoPages,Layout::from_size_align(1,1).unwrap(),WritePriority::from_band(domain))};
        assert!(pointer==self.bytes.as_mut_ptr().cast::<u8>(),"reissued capability has exactly the consumed slot origin");
        LiveCell {bytes:self.bytes}
    }
}
unsafe fn initialized(bytes:&[MaybeUninit<u8>],index:usize)->u8 {unsafe {bytes[index].assume_init()}}

fn owned_cycle<const B:usize,const P:usize>(domain:usize,index:usize,query:usize,value:u8)->bool {
    assert!(core::mem::size_of::<LiveSpan>()==256 && core::mem::align_of::<LiveSpan>()==256,"actual aligned span geometry");
    assert!(core::mem::size_of::<Slab>()==32 && slots(0)==28 && stride(0)==8,"actual class-zero slot geometry");
    let mut image=LiveSpan {header:slab(domain,Fields {free:NO_SLOT,bump:28,live:28,reserved:[0;SLAB_RESERVED]}),
        payload:[MaybeUninit::uninit();224]};
    image.payload[query].write(value);
    let ap=&mut image.header as *mut Slab;
    let mut b=slab(domain,Fields {free:NO_SLOT,bump:1,live:1,reserved:[0x71;SLAB_RESERVED]});
    let mut c=slab(domain,Fields {free:NO_SLOT,bump:1,live:1,reserved:[0x92;SLAB_RESERVED]});
    let bp=&mut b as *mut Slab;let cp=&mut c as *mut Slab;b.next=cp;c.previous=bp;
    let mut heap=AllocatorHeap::<B,P>::empty();heap.partial[domain][0]=bp;
    let start=index*8;
    let published;
    {
        let (left,rest)=image.payload.split_at_mut(start);let (cell,right)=rest.split_at_mut(8);
        let live=LiveCell {bytes:cell};
        let free=live.release(&mut heap,ap);
        published=heap.partial[domain][0]==ap;
        assert!(published && b.previous==ap && b.next==cp && c.previous==bp,"full-to-partial prepends before a populated suffix");
        assert!(unsafe {(*ap).live==27 && (*ap).bump==28 && (*ap).free==index as u16},"one free plus twenty-seven live slots partition the issued prefix");
        assert!(unsafe {initialized(free.bytes,0)==255 && initialized(free.bytes,1)==255},"new free word terminates the initialized one-slot free chain");
        if query<start {assert!(unsafe {initialized(left,query)}==value,"left live complement survives slot return");}
        else if start+8<=query {assert!(unsafe {initialized(right,query-start-8)}==value,"right live complement survives slot return");}
        else if start+2<=query {assert!(unsafe {initialized(free.bytes,query-start)}==value,"unused slot bytes survive free-word publication");}
        let live=free.issue(&mut heap,domain);
        assert!(heap.partial[domain][0]==bp && b.previous.is_null() && b.next==cp && c.previous==bp,"free-cell reuse fills and unlinks only the selected slab");
        assert!(unsafe {(*ap).live==28 && (*ap).bump==28 && (*ap).free==NO_SLOT},"reissue restores the full live/free/bump partition");
        live.bytes[0].write(value^0x5a);
        assert!(unsafe {initialized(live.bytes,0)}==value^0x5a,"the new live capability can initialize its exact requested byte");
    }
    let observed=unsafe {image.payload[query].assume_init()};
    assert!(observed==if query==start {value^0x5a}else if query==start+1 {255}else{value},"all queried initialization and byte effects rejoin the original span owner");
    assert!(b.live==1 && b.bump==1 && b.free==NO_SLOT && c.live==1 && c.bump==1 && c.free==NO_SLOT,"neighbor slot metadata survives the full release-reuse join");
    published
}
