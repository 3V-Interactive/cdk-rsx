// One exclusive initialized native image, supplied independently of metadata.
// Only counters are shared; they cannot mutate or alias the image.
struct Image<'a> {
    bytes: &'a mut [u8],
    writes: Rc<Cell<usize>>,
    grows: Rc<Cell<usize>>,
    offsets: [u64; 32],
}
impl<'a> Image<'a> {
    fn new(bytes: &'a mut [u8]) -> Self {
        Self { bytes, writes: Rc::new(Cell::new(0)), grows: Rc::new(Cell::new(0)), offsets: [0; 32] }
    }
}
// Proof-only restricted writer: one mutable image loan; checked uniform-input
// refinement plus full real native fill; no aliases or growth. Not a production
// implementation or a general theorem for arbitrary nonuniform Memory writes.
unsafe impl Memory for Image<'_> {
    fn len(&self) -> u64 { self.bytes.len() as u64 }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        self.grows.set(self.grows.get() + 1);
        if len <= self.len() { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        let input = self.bytes.get(start..end).ok_or(Error::Bounds)?;
        out.copy_from_slice(input);
        Ok(())
    }
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        if end > self.bytes.len() { return Err(Error::Bounds); }
        // A checked specialization of this consumer's uniform source writes.
        // Arbitrary input position is universally checked, not assumed zero.
        if !input.is_empty() {
            let index: usize = kani::any();
            kani::assume(index < input.len());
            assert!(input[index] == input[0], "complete clear write input is uniform at every selected position");
            unsafe { core::ptr::write_bytes(self.bytes.as_mut_ptr().add(start), input[0], input.len()); }
        }
        let count = self.writes.get();
        self.offsets[count] = offset;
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
fn image() -> &'static mut [u8] {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == 3 * BLOCK_BYTES as usize);
    bytes
}
fn slots(generation: u64, next: u64, neighbor_generation: u64) -> RetainedVec<Slot> {
    let mut slots = RetainedVec::with_capacity_in(4, Nyxus);
    slots.push(Slot { generation, next_free: next });
    slots.push(Slot { generation: neighbor_generation, next_free: LIVE });
    slots
}
