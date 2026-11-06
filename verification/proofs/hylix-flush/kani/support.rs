// This byte authority is constructed, initialized and never shared with another
// Memory owner. Its sparse arbitrary-byte shape is explicit, not a claim of
// arbitrary provider/cache construction. Counters own no byte authority.
struct OwnedImage {
    bytes: Box<[u8; 1024]>,
    writes: [(u64, usize); 2],
    count: usize,
}
unsafe impl Memory for OwnedImage {
    fn len(&self) -> u64 { 1024 }
    fn grow_to(&mut self, end: u64) -> Result<()> {
        if end <= self.len() { Ok(()) } else { Err(Error::Bounds) }
    }
    fn read(&self, at: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(start..end).ok_or(Error::Bounds)?);
        Ok(())
    }
    fn write(&mut self, at: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(at).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(Error::Bounds)?.copy_from_slice(input);
        self.writes[self.count] = (at, input.len());
        self.count += 1;
        Ok(())
    }
}
fn supplied(q: usize, old: u8, left: u8, right: u8)
    -> (WorkingSet<OwnedImage>, Rc<Segment>, Rc<Segment>) {
    let mut image = OwnedImage { bytes: Box::new([0; 1024]), writes: [(0, 0); 2], count: 0 };
    image.bytes[q] = old;
    let resident = |position| Segment { buffer: Buffer::Scoped(vec![0; 64]),
        dirty_start: Cell::new(usize::MAX), dirty_end: Cell::new(0), dirty_position: Cell::new(position) };
    let mut first = resident(0);
    let mut second = resident(1);
    if q < 512 { first.bytes_mut()[q] = old; } else { second.bytes_mut()[q - 512] = old; }
    first.bytes_mut()[8] = left;
    second.bytes_mut()[24] = right;
    first.mark(8, 9);
    second.mark(24, 25);
    let mut working = WorkingSet::new(image, WorkingSetConfig {
        segment_bytes: 512, max_segments: 2, retain_clean: true }).unwrap();
    working.begin(true).unwrap();
    // The selected source consumer uses this actual dirty Vec. The map producer
    // is deliberately not supplied: lookup embeds these two real Rc residents.
    working.state.get_mut().dirty.extend_from_slice(&[0, 512]);
    (working, Rc::new(first), Rc::new(second))
}
