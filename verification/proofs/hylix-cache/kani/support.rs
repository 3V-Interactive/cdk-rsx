// This initialized Box is the sole owner of the supplied backing image.
// It is not a second cached/metadata-only observer and has no Clone handle.
struct Image {
    bytes: Box<[u8; 8192]>,
    writes: Vec<(u64, usize)>,
    reads: Cell<usize>,
}
unsafe impl Memory for Image {
    fn len(&self) -> u64 { 8192 }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        if len <= self.len() { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let at = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = at.checked_add(out.len()).ok_or(Error::Bounds)?;
        let bytes = self.bytes.get(at..end).ok_or(Error::Bounds)?;
        out.copy_from_slice(bytes);
        self.reads.set(self.reads.get() + 1);
        Ok(())
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        let bytes = self.bytes.get_mut(start..end).ok_or(Error::Bounds)?;
        bytes.copy_from_slice(input);
        self.writes.push((at, input.len()));
        Ok(())
    }
}
const FIRST: u64 = 4096;
const COLLISION: u64 = FIRST + DESCRIPTOR_BYTES * DESCRIPTOR_CACHE_ENTRIES as u64;
const NEIGHBOR: u64 = FIRST + DESCRIPTOR_BYTES;

fn same_slab(a: Slab, b: Slab) -> bool {
    a.base == b.base && a.span == b.span && a.before == b.before && a.after == b.after
        && a.prev == b.prev && a.next == b.next && a.first == b.first && a.counter == b.counter
        && a.class == b.class && a.live == b.live && a.cursor == b.cursor && a.free == b.free
}
fn same_header(a: Header, b: Header) -> bool {
    a.generation == b.generation && a.len == b.len && a.class == b.class
}
fn slab(seed: u64) -> Slab {
    Slab { base: seed, span: seed.rotate_left(7), before: seed.rotate_left(13),
        after: seed.rotate_left(19), prev: seed.rotate_left(23), next: seed.rotate_left(31),
        first: seed as u32, counter: (seed >> 32) as u32, class: seed as u8,
        live: (seed >> 8) as u16, cursor: (seed >> 24) as u16, free: (seed >> 40) as u16 }
}
fn image() -> Image {
    Image { bytes: Box::new([0; 8192]), writes: Vec::new(), reads: Cell::new(0) }
}
fn seed(image: &mut Image, at: u64, value: Slab) {
    image.bytes[at as usize..at as usize + 64].copy_from_slice(&value.encode());
}
fn fixture(active: bool, writable: bool) -> Arena<Image> {
    Arena { working: crate::working_set::WorkingSet::new(image(), active, writable),
        allocator: RefCell::new(None), slab_cache: RefCell::new([None; DESCRIPTOR_CACHE_ENTRIES]),
        dirty_slabs: Cell::new(0), header_cache: RefCell::new([None; HEADER_CACHE_ENTRIES]) }
}
fn disk(arena: &Arena<Image>, at: u64) -> Slab {
    let image = arena.working.memory.borrow();
    Slab::decode(&image.bytes[at as usize..at as usize + 64])
}
fn cached(arena: &Arena<Image>, at: u64) -> (u64, Slab) {
    arena.slab_cache.borrow()[Arena::<Image>::cache_slot(at)].unwrap()
}
fn writes(arena: &Arena<Image>) -> usize { arena.working.memory.borrow().writes.len() }
fn reads(arena: &Arena<Image>) -> usize { arena.working.memory.borrow().reads.get() }
fn block(offset: u64, generation: u64) -> Block { Block { offset, generation } }
fn header_generation_in_slot_one() -> u64 {
    // This named bounded history fixes exactly the16 hash-input bits. All
    // other48 bits, including the top bit, remain symbolic. Hash geometry is
    // checked separately over every u64 rather than inferred from this seed.
    (kani::any::<u64>() & !(0xffu64 | (0xffu64 << 26))) | 1
}
