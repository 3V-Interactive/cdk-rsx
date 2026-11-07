// One real initialized owner supplies both the protected descriptor bytes and
// their named payload intervals. No Clone or second writer exists.
struct Image {
    bytes: Box<[u8;8192]>,
    writes: Vec<(u64,usize)>,
}
unsafe impl Memory for Image {
    fn len(&self)->u64 {8192}
    fn grow_to(&mut self,end:u64)->Result<()> {
        if end<=self.len() {Ok(())} else {Err(Error::Capacity)}
    }
    fn read(&self,at:u64,out:&mut[u8])->Result<()> {
        let start=usize::try_from(at).map_err(|_|Error::Bounds)?;
        let end=start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);Ok(())
    }
    fn write(&mut self,at:u64,input:&[u8])->Result<()> {
        let start=usize::try_from(at).map_err(|_|Error::Bounds)?;
        let end=start.checked_add(input.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(Error::Bounds)?.copy_from_slice(input);
        self.writes.push((at,input.len()));Ok(())
    }
}
const LEFT:u64=4096;
const OLD:u64=4160;
const RIGHT:u64=4224;
const FRESH:u64=4288;
const ISLAND_END:u64=4608;
fn same(a:Slab,b:Slab)->bool {
    a.base==b.base && a.span==b.span && a.before==b.before && a.after==b.after
    && a.prev==b.prev && a.next==b.next && a.first==b.first && a.counter==b.counter
    && a.class==b.class && a.live==b.live && a.cursor==b.cursor && a.free==b.free
}
fn fixture(q:usize,byte:u8)->(Arena<Image>,Slab,Slab,Slab) {
    let left=Slab {base:4608,span:512,after:OLD,class:4,first:1,counter:1,live:1,cursor:1,..Slab::default()};
    let old=Slab {base:5120,span:512,before:LEFT,after:RIGHT,counter:COUNTER_MAX,..Slab::default()};
    let right=Slab {base:5632,span:512,before:OLD,class:4,first:1,counter:1,live:1,cursor:1,..Slab::default()};
    let mut image=Image {bytes:Box::new([0;8192]),writes:Vec::with_capacity(4)};
    image.bytes[q]=byte;
    for (at,value) in [(LEFT,left),(OLD,old),(RIGHT,right)] {
        image.bytes[at as usize..at as usize+64].copy_from_slice(&value.encode());
    }
    let arena=Arena {working:crate::working_set::WorkingSet::new(image,true,true),
        allocator:RefCell::new(Some(Allocator {end:6144,tail:RIGHT,descriptor_cursor:FRESH,descriptor_limit:ISLAND_END,
            descriptor_free:0,free_mask:0,bins:[0;BINS],frees:[0;FREE_BINS],dirty_bins:0,dirty_frees:0,dirty_common:false})),
        slab_cache:RefCell::new([None;DESCRIPTOR_CACHE_ENTRIES]),dirty_slabs:Cell::new(0),
        header_cache:RefCell::new([None;HEADER_CACHE_ENTRIES])};
    (arena,left,old,right)
}
fn disk(arena:&Arena<Image>,at:u64)->Slab {
    Slab::decode(&arena.working.memory.borrow().bytes[at as usize..at as usize+64])
}
