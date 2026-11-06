// Explicit call-protocol model for the imported Memory effects. It owns no
// physical bytes and does not establish a Memory implementation theorem.
struct MemoryCalls {
    writes: Rc<Cell<usize>>,
    grows: usize,
    offsets: [u64; 32],
    sizes: [usize; 32],
}
impl MemoryCalls {
    fn new() -> Self { Self { writes: Rc::new(Cell::new(0)), grows: 0, offsets: [0; 32], sizes: [0; 32] } }
}
// Verification-only adapter: byte effects/physical authority are imported laws.
unsafe impl Memory for MemoryCalls {
    fn len(&self) -> u64 { 3 * BLOCK_BYTES }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.grows += 1;
        if len <= self.len() { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, _: u64, _: &mut [u8]) -> Result<()> { Err(Error::InvalidInput("byte effects not modeled")) }
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<()> {
        let end = offset.checked_add(input.len() as u64).ok_or(Error::Bounds)?;
        if end > self.len() { return Err(Error::Bounds); }
        if !input.is_empty() {
            let index: usize = kani::any();
            kani::assume(index < input.len());
            assert!(input[index] == 0, "actual complete clear supplies zero at every arbitrary source position");
        }
        let count = self.writes.get();
        self.offsets[count] = offset;
        self.sizes[count] = input.len();
        self.writes.set(count + 1);
        Ok(())
    }
}
struct Observed<S> {
    sink: S,
    writes: Rc<Cell<usize>>,
    reserves: usize,
    pushes: usize,
    writes_at_push: usize,
}
impl<S> Observed<S> {
    fn new(sink: S, writes: Rc<Cell<usize>>) -> Self {
        Self { sink, writes, reserves: 0, pushes: 0, writes_at_push: 0 }
    }
}
impl<S: PageSink> PageSink for Observed<S> {
    fn reserve_pages(&mut self, additional: usize) {
        self.reserves += 1;
        self.sink.reserve_pages(additional);
    }
    fn push_page(&mut self, page: Page) {
        self.writes_at_push = self.writes.get();
        self.pushes += 1;
        self.sink.push_page(page);
    }
}
fn slots(generation: u64, next: u64, neighbor_generation: u64) -> RetainedVec<Slot> {
    let mut slots = RetainedVec::with_capacity_in(4, Nyxus);
    slots.push(Slot { generation, next_free: next });
    slots.push(Slot { generation: neighbor_generation, next_free: LIVE });
    slots
}
