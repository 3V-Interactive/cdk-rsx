// The sole byte owner is the same Image declaration/writer body as the checked
// B10 producer. This adapter adds tracing and maps its unit bounds refusal.
struct Domain<'a> {
    image: writer::Image<'a>,
    reads: Cell<usize>,
    writes: Vec<(u64, usize)>,
}
unsafe impl Memory for Domain<'_> {
    fn len(&self) -> u64 { self.image.bytes.len() as u64 }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        if len <= self.len() { Ok(()) } else { Err(Error::Capacity) }
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        if offset > self.len() { return Err(Error::Bounds); }
        let start = offset as usize;
        if out.len() > self.image.bytes.len() - start { return Err(Error::Bounds); }
        out.copy_from_slice(&self.image.bytes[start..start + out.len()]);
        self.reads.set(self.reads.get() + 1);
        Ok(())
    }
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<()> {
        writer::Memory::write(&mut self.image, offset, input).map_err(|_| Error::Bounds)?;
        self.writes.push((offset, input.len()));
        Ok(())
    }
}
