// One preallocated, initialized slot. This is the lower byte contract used by
// the selected Store miss and flush, with allocation and resizing disabled.
struct Slot {
    block: Block,
    bytes: [u8; 17],
    writes: usize,
}

impl Slot {
    fn range(&self, block: Block, at: u64, len: usize) -> EngineResult<std::ops::Range<usize>> {
        let start = usize::try_from(at).map_err(|_| EngineError::Bounds)?;
        let end = start.checked_add(len).ok_or(EngineError::Bounds)?;
        if block != self.block || end > self.bytes.len() {
            return Err(EngineError::Bounds);
        }
        Ok(start..end)
    }
}

impl Storage for Slot {
    fn frame_begin(&self, _: bool) -> EngineResult<()> { Ok(()) }
    fn frame_finish(&mut self) -> EngineResult<()> { Ok(()) }
    fn frame_discard(&self) {}
    fn allocate(&mut self, _: u64) -> EngineResult<Block> { Err(EngineError::Bounds) }
    fn deallocate(&mut self, _: Block) -> EngineResult<()> { Err(EngineError::Bounds) }
    fn resize(&mut self, _: Block, _: u64) -> EngineResult<Block> { Err(EngineError::Bounds) }
    fn len(&self, block: Block) -> EngineResult<u64> {
        self.range(block, 0, 0)?;
        Ok(self.bytes.len() as u64)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> EngineResult<()> {
        out.copy_from_slice(&self.bytes[self.range(block, at, out.len())?]);
        Ok(())
    }
    fn read_with(&self, block: Block, at: u64, len: usize,
                 visit: &mut dyn FnMut(&[u8]) -> EngineResult<()>) -> EngineResult<()> {
        visit(&self.bytes[self.range(block, at, len)?])
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> EngineResult<()> {
        let range = self.range(block, at, bytes.len())?;
        self.bytes[range].copy_from_slice(bytes);
        self.writes += 1;
        Ok(())
    }
}

struct Module;
// The initialized typed Box supplies the reference. These fixed contract tags
// model one compatible opening and have no ABI or upgrade meaning.
unsafe impl crate::NyxusData for Record<Row> {
    const __NYXUS_POLICY: [u8; 32] = [19; 32];
}
unsafe impl crate::ModuleMemory for Module {
    type Data = Record<Row>;
    type Children = ();
    const CONTRACT: [u8; 32] = [23; 32];
    fn physical_contract() -> [u8; 32] { [31; 32] }
}
unsafe impl super::ModuleMemory for Module { type HylixData = Row; }
const KEY: MemoryKey<Module> = unsafe { MemoryKey::new() };

fn payload(tag: u8, entered: u64, completed: u64) -> [u8; 17] {
    // Independent of the derive, Field offsets and SDK Codec.
    let mut bytes = [0; 17];
    bytes[0] = tag;
    bytes[1..9].copy_from_slice(&entered.to_le_bytes());
    bytes[9..].copy_from_slice(&completed.to_le_bytes());
    bytes
}

#[kani::proof]
#[kani::unwind(4)]
fn nested_writeback() {
    let tag = kani::any::<u8>();
    let sibling = kani::any::<u64>();
    let original = kani::any::<u64>();
    let next = kani::any::<u64>();
    let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
    let initial = payload(tag, sibling, original);
    let mut slot = Slot { block, bytes: initial, writes: 0 };
    let (directory, store) = backend::fixture_store(31);
    let owner = Box::new_in(PhysicalModule::<Module> {
        data: RefCell::new(Record { block, marker: PhantomData }),
        children: (),
    }, Nyxus);
    let (pointer, _) = Box::into_raw_with_allocator(owner);
    let id = store.insert::<Module>(pointer.expose_provenance()).unwrap();
    store.update(id, |slot| slot.state = backend::ROOT).unwrap();
    store.set_root(id);
    let reference = store.bind::<Module>(id).unwrap();
    let cx = ManuallyDrop::new(scope::Context::fixture_new(&store));
    let field = Row::FIELDS.metrics.then(Metrics::FIELDS.completed);
    let ((observed_tag, entered, completed), published) = cx.fixture_guard_boundary(|access| {
        let mut write = selected_write_field_in(reference, access, &KEY, field, &slot)?;
        let before = *write;
        let denied = matches!(reference.read(access, &KEY), Err(Error::Borrowed));
        assert!(denied && cx.fixture_loan_count() == 1, "field guard excludes a competing record read");
        *write = next;
        drop(write);
        let available = unsafe { (*pointer).data.try_borrow_mut().is_ok() };
        assert!(available && cx.fixture_loan_count() == 0, "dropping the mapped write frees its native loan");
        kani::cover!(sibling != original && original != next && sibling != next,
                     "distinct nested field values and a changed result are reachable");
        kani::cover!(next == original, "equal value writes still reach the guard");
        cx.records.fixture_with::<Row, _>(|cached| {
            assert!(cached.unborrowed(), "dropping the mapped write frees the decoded record");
            let row = cached.value.borrow();
            assert!(before == original && row.tag == tag && row.metrics.entered == sibling
                    && row.metrics.completed == next && *field.get(&row) == next,
                    "native field is exactly metrics.completed");
            let observed = (row.tag, row.metrics.entered, row.metrics.completed);
            drop(row);
            assert!(slot.bytes == initial && slot.writes == 0, "guard release preserves pre-flush bytes");
            let dirty = cached.dirty.get();
            cached.selected_flush_in(block, &mut slot)?;
            let published = dirty && !cached.dirty.get() && slot.writes == 1;
            cached.selected_flush_in(block, &mut slot)?;
            Ok((observed, published && !cached.dirty.get()))
        })
    }).unwrap();
    scope::assert_quiescent();
    // Read through the provider, never the transient snapshot.
    let fresh = load::<Row>(&slot, block).unwrap();
    let part = cdk_rsx_engine_hylix::read_value::<u64>(&slot, block, field.offset() as u64).unwrap();
    assert!(part == fresh.metrics.completed,
            "encoded field selects the named scalar after publication");
    assert!(published && slot.writes == 1 && slot.bytes == payload(observed_tag, entered, completed)
            && fresh.tag == observed_tag && fresh.metrics.entered == entered
            && fresh.metrics.completed == completed,
            "one publication preserves the sibling and stores the edit");
    std::mem::forget(store);
    std::mem::forget(directory);
}
