// One exclusive supplied image owns all physical ranges. QueryImage is an
// explicit point-query projection of successful Memory byte effects, not a
// physical provider implementation. Its small point state is seeded from the
// actual owner; IO changes that abstraction, not the separately retained bytes.
// Unobserved bytes and concrete provider effects are not simulated.
struct QueryImage<'a> {
    bytes: &'a mut [u8],
    points: [u8; 5],
    query: usize,
    logical_len: u64,
    writes: Rc<Cell<usize>>,
    grows: Rc<Cell<usize>>,
}
impl<'a> QueryImage<'a> {
    fn new(bytes: &'a mut [u8], query: u16) -> Self {
        let q = query as usize;
        let points = [bytes[q], bytes[BLOCK_BYTES as usize+q], bytes[2*BLOCK_BYTES as usize+q], bytes[3*BLOCK_BYTES as usize+q], bytes[4*BLOCK_BYTES as usize+q]];
        Self { bytes, points, query: q, logical_len: 4 * BLOCK_BYTES,
            writes: Rc::new(Cell::new(0)), grows: Rc::new(Cell::new(0)) }
    }
}
// The imported Image::write theorem supplies this exact successful-write
// point law; zero fresh suffix is a separate explicit physical growth law.
// The current call instantiation has no changing external provider failures.
unsafe impl Memory for QueryImage<'_> {
    fn len(&self) -> u64 { self.logical_len }
    fn grow_to(&mut self, new_len: u64) -> Result<()> {
        if new_len > self.bytes.len() as u64 { return Err(Error::Capacity); }
        if new_len > self.logical_len {
            for physical in 0..5 {
                let selected = physical * BLOCK_BYTES as usize + self.query;
                if self.logical_len as usize <= selected && selected < new_len as usize {
                    self.points[physical] = 0;
                }
            }
            self.logical_len = new_len;
        }
        self.grows.set(self.grows.get() + 1);
        Ok(())
    }
    fn read(&self, _: u64, _: &mut [u8]) -> Result<()> {
        Err(Error::InvalidInput("read is outside this issuance projection"))
    }
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        if end as u64 > self.logical_len { return Err(Error::Bounds); }
        for physical in 0..5 {
            let selected = physical * BLOCK_BYTES as usize + self.query;
            if start <= selected && selected < end {
                self.points[physical] = input[selected - start];
            }
        }
        self.writes.set(self.writes.get() + 1);
        Ok(())
    }
}

trait Inspect {
    fn count(&self) -> usize;
    fn page(&self, index: usize) -> Page;
}
impl Inspect for RetainedVec<Page> {
    fn count(&self) -> usize { self.len() }
    fn page(&self, index: usize) -> Page { self[index] }
}
impl Inspect for PageDirectory {
    fn count(&self) -> usize { self.len() }
    fn page(&self, index: usize) -> Page { self[index] }
}
struct Observed<S> {
    sink: S,
    writes: Rc<Cell<usize>>,
    grows: Rc<Cell<usize>>,
    reserves: usize,
    pushes: usize,
    writes_at_push: [usize; 2],
    grows_at_push: [usize; 2],
}
impl<S> Observed<S> {
    fn new(sink: S, writes: Rc<Cell<usize>>, grows: Rc<Cell<usize>>) -> Self {
        Self { sink, writes, grows, reserves: 0, pushes: 0,
            writes_at_push: [0; 2], grows_at_push: [0; 2] }
    }
}
impl<S: PageSink> PageSink for Observed<S> {
    fn reserve_pages(&mut self, additional: usize) {
        self.reserves += 1;
        self.sink.reserve_pages(additional);
    }
    fn push_page(&mut self, page: Page) {
        self.writes_at_push[self.pushes] = self.writes.get();
        self.grows_at_push[self.pushes] = self.grows.get();
        self.pushes += 1;
        self.sink.push_page(page);
    }
}
fn supplied_image() -> &'static mut [u8] {
    let bytes = kani::arbitrary::any_slice_mut_unbounded::<u8>();
    kani::assume(bytes.len() == 5 * BLOCK_BYTES as usize);
    bytes
}
fn initial_slots(high: bool) -> RetainedVec<Slot> {
    let mut slots = RetainedVec::with_capacity_in(4, Nyxus);
    slots.push(Slot { generation: 7, next_free: LIVE });
    slots.push(Slot { generation: 11, next_free: LIVE });
    slots.push(Slot { generation: if high { u64::MAX - 1 } else { 13 }, next_free: 0 });
    slots
}
