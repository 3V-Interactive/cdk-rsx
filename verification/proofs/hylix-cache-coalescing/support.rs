// The actual Image/Memory implementation and descriptor codec observers are
// selected unchanged from hylix-histories. This fixture supplies one admitted
// graph and one coherent dirty overlay, not a production Arena constructor.
const LEFT: u64 = 4096;
const GUARD: u64 = 4160;
const FREE: u64 = 4224;
const RELEASED: u64 = 5120; // cache_slot(LEFT) == cache_slot(RELEASED) == 0
const ISLAND_END: u64 = 6144;

fn fixture(q: usize, byte: u8, b: u32, c: u32) -> (Arena<Image>, Slab, Slab, Slab) {
    let guard = Slab {base:6144,span:512,after:LEFT,first:3,counter:3,class:4,live:1,cursor:1,..Slab::default()};
    let left = Slab {base:6656,span:512,before:GUARD,after:RELEASED,counter:b,..Slab::default()};
    let released = Slab {base:7168,span:512,before:LEFT,first:c,counter:c,class:4,live:1,cursor:1,..Slab::default()};
    let mut image = Image {bytes:Box::new([0;8192]),writes:Vec::with_capacity(8)};
    image.bytes[q] = byte;
    let old_left = Slab {counter:b-1,..left};
    for (at,value) in [(LEFT,old_left),(GUARD,guard),(FREE,Slab {counter:5,..Slab::default()}),(RELEASED,released)] {
        image.bytes[at as usize..at as usize+64].copy_from_slice(&value.encode());
    }
    let mut frees = [0;FREE_BINS]; frees[9] = LEFT;
    let mut cache = [None;DESCRIPTOR_CACHE_ENTRIES];
    cache[0] = Some((LEFT,left));
    let arena = Arena {
        working:crate::working_set::WorkingSet::new(image,true,true),
        allocator:RefCell::new(Some(Allocator {end:7680,tail:RELEASED,
            descriptor_cursor:5184,descriptor_limit:5632,descriptor_free:FREE,
            free_mask:1<<9,bins:[0;BINS],frees,dirty_bins:0,dirty_frees:0,dirty_common:false})),
        slab_cache:RefCell::new(cache),dirty_slabs:Cell::new(1),
        header_cache:RefCell::new([None;HEADER_CACHE_ENTRIES]),
    };
    (arena,guard,left,released)
}
fn token(at:u64,base:u64,counter:u32)->Block {
    Block {offset:base+HEADER_BYTES,generation:((at>>4)<<COUNTER_BITS)|counter as u64}
}
fn retired(counter:u32,next:u64)->Slab {
    Slab {counter,next,..Slab::default()}
}
