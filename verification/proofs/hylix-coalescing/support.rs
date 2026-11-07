// One exclusive seven-key descriptor table; not physical descriptor IO/cache.
#[derive(Clone,Copy,Debug)]
enum Error {Capacity,Corrupt(&'static str)}
type Result<T> = core::result::Result<T,Error>;
struct Working;
impl Working {fn abort(&self,_:Error)->! {panic!("metadata IO abort")}}
struct Graph {rows:[Slab;7],allocator:RefCell<Option<Allocator>>,working:Working,origin:u64}
fn descriptor_index(at:u64)->usize {
    assert!(at>=4096 && at<4544 && at%64==0,"DESCRIPTOR_TABLE_KEY_IS_CANONICAL");
    ((at-4096)/64) as usize
}
impl Graph {
    fn slab(&self,at:u64)->Result<Slab> {Ok(self.rows[descriptor_index(at)])}
    fn save_slab(&mut self,at:u64,value:Slab) {self.rows[descriptor_index(at)]=value;}
}
fn valid_counter()->u32 {(kani::any::<u32>()&COUNTER_MAX).max(1)}
fn fixture(tail:bool,b:u32,c:u32,a:u32,p:u32,r:u32,free:u32,origin:u64)->Graph {
    let z=Slab::default();let successor=if tail {0}else{4352};
    let rows=[
        Slab{base:7168,span:512,before:4288,after:4160,next:if tail {0}else{4224},counter:b,..z},
        Slab{base:7680,span:512,before:4096,after:if tail {0}else{4224},first:c,counter:c,class:4,live:1,cursor:1,..z},
        if tail {Slab{counter:COUNTER_MAX,..z}} else {Slab{base:8192,span:512,before:4160,after:successor,prev:4096,counter:a,..z}},
        Slab{base:6656,span:512,before:4480,after:4096,first:p,counter:p,class:4,live:1,cursor:1,..z},
        if tail {Slab{counter:COUNTER_MAX,..z}} else {Slab{base:8704,span:512,before:4224,first:r,counter:r,class:4,live:1,cursor:1,..z}},
        Slab{counter:free,..z},
        Slab{base:4608,span:2048,after:4288,..z},
    ];
    let mut frees=[0;FREE_BINS];frees[9]=4096;frees[11]=4480;
    let allocator=Allocator{end:if tail {8192}else{9216},tail:if tail {4160}else{4352},descriptor_cursor:4544,descriptor_limit:4608,descriptor_free:4416,
        free_mask:(1<<9)|(1<<11),bins:[0;BINS],frees,dirty_bins:0,dirty_frees:0,dirty_common:false};
    Graph{rows,allocator:RefCell::new(Some(allocator)),working:Working,origin}
}
fn token(at:u64,base:u64,counter:u32)->Block {
    Block{offset:base+HEADER_BYTES,generation:((at>>4)<<COUNTER_BITS)|counter as u64}
}
fn inactive(s:&Slab,counter:u32,next:u64)->bool {
    s.base==0 && s.span==0 && s.before==0 && s.after==0 && s.prev==0 && s.next==next
        && s.first==0 && s.counter==counter && s.class==0 && s.live==0 && s.cursor==0 && s.free==0
}
fn same(a:&Slab,b:&Slab)->bool {
    a.base==b.base && a.span==b.span && a.before==b.before && a.after==b.after && a.prev==b.prev && a.next==b.next
        && a.first==b.first && a.counter==b.counter && a.class==b.class && a.live==b.live && a.cursor==b.cursor && a.free==b.free
}
