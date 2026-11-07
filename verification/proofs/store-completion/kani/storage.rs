// One exclusive initialized byte owner supplies a lawful finite Storage. This
// is a lower storage contract instance, not an Arena/IC authority theorem.
#[derive(Default)]
struct Events {
    begins: Cell<u8>,
    read_begins: Cell<u8>,
    discards: Cell<u8>,
    provider_drops: Cell<u8>,
}
struct Image {
    events: std::rc::Rc<Events>,
    bytes: Box<[[u8; 2]; 4]>,
    live: [bool; 4],
    generations: [u64; 4],
    retired: [u8; 4],
    reads: Cell<usize>,
    writes: usize,
    finishes: usize,
}
impl Image {
    fn new() -> Self {
        Self { events: std::rc::Rc::new(Events::default()), bytes: Box::new([[0; 2]; 4]), live: [false; 4], generations: [0; 4],
            retired: [0; 4], reads: Cell::new(0), writes: 0, finishes: 0 }
    }
    fn index(&self, block: Block) -> EngineResult<usize> {
        let offset = block.offset();
        if offset == 0 || offset > 4 { return Err(EngineError::Bounds); }
        let index = (offset - 1) as usize;
        if !self.live[index] || self.generations[index] != block.generation() { return Err(EngineError::Bounds); }
        Ok(index)
    }
}
impl Storage for Image {
    fn frame_begin(&self, write: bool) -> EngineResult<()> {
        self.events.begins.set(self.events.begins.get() + 1);
        if !write { self.events.read_begins.set(self.events.read_begins.get() + 1); }
        Ok(())
    }
    fn frame_finish(&mut self) -> EngineResult<()> { self.finishes += 1; Ok(()) }
    fn frame_discard(&self) { self.events.discards.set(self.events.discards.get() + 1); }
    fn allocate(&mut self, len: u64) -> EngineResult<Block> {
        if len != 2 { return Err(EngineError::Bounds); }
        let mut index = 0;
        while index < self.live.len() && self.live[index] { index += 1; }
        if index == self.live.len() { return Err(EngineError::Bounds); }
        self.generations[index] = self.generations[index].checked_add(1).ok_or(EngineError::Overflow)?;
        self.live[index] = true;
        Ok(cdk_rsx_engine_hylix::fixture_block(index as u64 + 1, self.generations[index]))
    }
    fn deallocate(&mut self, block: Block) -> EngineResult<()> {
        let index = self.index(block)?;
        self.live[index] = false;
        self.retired[index] += 1;
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> EngineResult<Block> {
        self.index(block)?;
        if len == 2 { Ok(block) } else { Err(EngineError::Bounds) }
    }
    fn len(&self, block: Block) -> EngineResult<u64> { self.index(block)?; Ok(2) }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> EngineResult<()> {
        let index = self.index(block)?;
        let start = usize::try_from(at).map_err(|_| EngineError::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(EngineError::Bounds)?;
        out.copy_from_slice(self.bytes[index].get(start..end).ok_or(EngineError::Bounds)?);
        self.reads.set(self.reads.get() + 1);
        Ok(())
    }
    fn read_with(&self, block: Block, at: u64, len: usize,
        visit: &mut dyn FnMut(&[u8]) -> EngineResult<()>) -> EngineResult<()> {
        let index = self.index(block)?;
        let start = usize::try_from(at).map_err(|_| EngineError::Bounds)?;
        let end = start.checked_add(len).ok_or(EngineError::Bounds)?;
        let bytes = self.bytes[index].get(start..end).ok_or(EngineError::Bounds)?;
        self.reads.set(self.reads.get() + 1);
        visit(bytes)
    }
    fn write(&mut self, block: Block, at: u64, input: &[u8]) -> EngineResult<()> {
        let index = self.index(block)?;
        let start = usize::try_from(at).map_err(|_| EngineError::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(EngineError::Bounds)?;
        self.bytes[index].get_mut(start..end).ok_or(EngineError::Bounds)?.copy_from_slice(input);
        self.writes += 1;
        Ok(())
    }
}
struct Row { scalar: u8, edge: u8 }
impl Codec for Row {
    const __CODEC_POLICY: [u8; 32] = [1; 32];
    const SIZE: usize = 2;
    fn encode(&self, out: &mut [u8]) { out[0] = self.scalar; out[1] = self.edge; }
    fn decode(bytes: &[u8]) -> EngineResult<Self> {
        if bytes.len() != 2 { return Err(EngineError::Bounds); }
        Ok(Self { scalar: bytes[0], edge: bytes[1] })
    }
}
unsafe impl HylixValue for Row {
    fn retire(self, storage: &mut dyn Storage) -> EngineResult<()> {
        if self.edge != 0 { storage.deallocate(cdk_rsx_engine_hylix::fixture_block(u64::from(self.edge), 1))?; }
        Ok(())
    }
}

impl Drop for Image {
    fn drop(&mut self) { self.events.provider_drops.set(self.events.provider_drops.get() + 1); }
}
