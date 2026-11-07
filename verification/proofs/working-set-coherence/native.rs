struct Image {
    bytes: Vec<u8>,
    fail: Cell<bool>,
    writes: Vec<(u64, usize)>,
}
unsafe impl Memory for Image {
    fn len(&self) -> u64 { self.bytes.len() as u64 }
    fn grow_to(&mut self, len: u64) -> Result<()> {
        if len > self.len() { self.bytes.resize(len as usize, 0); }
        Ok(())
    }
    fn read(&self, offset: u64, out: &mut [u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(out.len()).ok_or(Error::Bounds)?;
        let source = self.bytes.get(start..end).ok_or(Error::Bounds)?;
        if self.fail.replace(false) {
            let count = out.len().min(8);
            out[..count].copy_from_slice(&source[..count]);
            return Err(Error::Bounds);
        }
        out.copy_from_slice(source);
        Ok(())
    }
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<()> {
        let start = usize::try_from(offset).map_err(|_| Error::Bounds)?;
        let end = start.checked_add(input.len()).ok_or(Error::Bounds)?;
        self.bytes.get_mut(start..end).ok_or(Error::Bounds)?.copy_from_slice(input);
        self.writes.push((offset, input.len()));
        Ok(())
    }
}

fn dirty_transitions() {
    for reverse in [false, true] {
        for remove_first in [false, true] {
            let mut state = State::default();
            for offset in [0, 512] {
                state.segments.insert(offset, Rc::new(Segment {
                    buffer: Buffer::Scoped(vec![offset + 17]),
                    dirty_start: Cell::new(usize::MAX), dirty_end: Cell::new(0),
                    dirty_position: Cell::new(0),
                }));
                state.fifo.push_back(offset);
            }
            let order = if reverse { [512, 0] } else { [0, 512] };
            for offset in order { state.mark_dirty(offset, 2, 5); }
            state.mark_dirty(0, 0, 3);
            assert_eq!(state.segments[&0].range(), Some((0, 5)));
            assert_eq!(state.dirty, order);
            let index = usize::from(!remove_first);
            let victim_key = order[index];
            let neighbor_key = order[1 - index];
            let neighbor = Rc::clone(&state.segments[&neighbor_key]);
            let lent = neighbor.bytes();
            let expected = lent.to_vec();
            let pointer = lent.as_ptr();
            let victim = state.segments.remove(&victim_key).unwrap();
            state.remove_dirty(victim_key, &victim);
            assert_eq!(state.dirty, [neighbor_key]);
            assert_eq!(neighbor.dirty_position.get(), 0);
            assert_eq!(lent.as_ptr(), pointer);
            assert_eq!(lent, expected);
            assert_eq!(victim.range(), None);
        }
    }
}

fn failed_refill_with_pinned_dirty_neighbor() {
    let mut image = Image { bytes: vec![0; 2048], fail: Cell::new(false), writes: Vec::new() };
    image.bytes[1024..1536].fill(43);
    let mut working = WorkingSet::new(image, WorkingSetConfig {
        segment_bytes: 512, max_segments: 2, retain_clean: true,
    }).unwrap();
    working.begin(true).unwrap();
    working.write(8, &[17; 8]).unwrap();
    working.write(512 + 24, &[29; 8]).unwrap();
    let pin = working.load(512).unwrap();
    let lent = pin.bytes();
    let pointer = lent.as_ptr();
    working.memory.borrow().fail.set(true);
    assert!(matches!(working.load(1024), Err(Error::Bounds)));
    assert_eq!(lent.as_ptr(), pointer);
    assert_eq!(&lent[24..32], &[29; 8]);
    assert_eq!(pin.dirty_position.get(), 0);
    {
        let state = working.state.borrow();
        assert_eq!(state.dirty, [512]);
        assert_eq!(state.fifo.iter().copied().collect::<Vec<_>>(), [512]);
        assert_eq!(state.segments.len(), 1);
        assert!(Rc::ptr_eq(&state.segments[&512], &pin));
        assert_eq!(state.pools.len(), 1);
        assert_eq!(state.pools[0].free.get().count_ones(), 127);
        assert_eq!(state.pools[0].initialized.get(), 3);
    }
    {
        let memory = working.memory.borrow();
        assert_eq!(memory.writes, [(8, 8)]);
        assert_eq!(&memory.bytes[8..16], &[17; 8]);
        assert_eq!(&memory.bytes[512 + 24..512 + 32], &[0; 8]);
    }
    drop(pin);
    // A successful retry overwrites the complete partially filled recycled slot.
    let target = working.load(1024).unwrap();
    assert!(target.bytes().iter().all(|byte| *byte == 43));
    drop(target);
    working.finish().unwrap();
    assert_eq!(working.memory.borrow().writes, [(8, 8), (512 + 24, 8)]);
    assert!(working.state.borrow().dirty.is_empty());
    assert!(working.state.borrow().segments.values().all(|segment| segment.range().is_none()));
    working.discard();
    working.begin(false).unwrap();
    let mut bytes = [0; 8];
    working.read(8, &mut bytes).unwrap();
    assert_eq!(bytes, [17; 8]);
    working.read(512 + 24, &mut bytes).unwrap();
    assert_eq!(bytes, [29; 8]);
    working.discard();
}

fn all_pinned_bypass_then_rotated_victim_retry_finish() {
    let mut image = Image { bytes: vec![0; 2048], fail: Cell::new(false), writes: Vec::new() };
    image.bytes[1024..1536].fill(43);
    let mut working = WorkingSet::new(image, WorkingSetConfig {
        segment_bytes: 512, max_segments: 2, retain_clean: true,
    }).unwrap();
    working.begin(true).unwrap();
    // FIFO and dirty order deliberately differ: eviction of 512 must repair
    // resident 0's dirty inverse while its actual byte slice stays borrowed.
    drop(working.load(0).unwrap());drop(working.load(512).unwrap());
    working.write(512 + 24, &[29; 8]).unwrap();working.write(8, &[17; 8]).unwrap();
    let first = working.load(0).unwrap();let second = working.load(512).unwrap();
    let first_view = working.view().unwrap();let second_view = working.view().unwrap();
    let lent = first.bytes();let address = lent.as_ptr();let second_address = second.bytes().as_ptr();
    let scratch = working.load(1024).unwrap();
    assert!(scratch.bytes().iter().all(|byte| *byte == 43));
    assert_eq!(Rc::strong_count(&scratch), 1);
    {
        let state = working.state.borrow();
        assert_eq!(state.segments.len(), 2);assert!(!state.segments.contains_key(&1024));
        assert_eq!(state.fifo.iter().copied().collect::<Vec<_>>(), [0, 512]);
        assert_eq!(state.dirty, [512, 0]);assert_eq!(first.dirty_position.get(), 1);
        assert_eq!(state.pools.len(), 1);assert_eq!(state.pools[0].free.get().count_ones(), 126);
    }
    assert!(working.memory.borrow().writes.is_empty());assert_eq!(working.views.get(), 2);
    drop(scratch);drop(second);drop(second_view);
    working.memory.borrow().fail.set(true);
    assert!(matches!(working.load(1024), Err(Error::Bounds)));
    assert_eq!(lent.as_ptr(), address);assert_eq!(&lent[8..16], &[17; 8]);
    assert_eq!(first.dirty_position.get(), 0);assert_eq!(working.views.get(), 1);
    {
        let state = working.state.borrow();
        assert_eq!(state.segments.len(), 1);assert!(Rc::ptr_eq(&state.segments[&0], &first));
        assert_eq!(state.fifo.iter().copied().collect::<Vec<_>>(), [0]);assert_eq!(state.dirty, [0]);
        assert_eq!(state.pools[0].free.get().count_ones(), 127);
    }
    assert_eq!(working.memory.borrow().writes, [(512 + 24, 8)]);
    assert_eq!(&working.memory.borrow().bytes[512 + 24..512 + 32], &[29; 8]);
    let target = working.load(1024).unwrap();
    assert_eq!(target.bytes().as_ptr(), second_address);
    assert!(target.bytes().iter().all(|byte| *byte == 43));
    assert_eq!(lent.as_ptr(), address);assert_eq!(&lent[8..16], &[17; 8]);
    assert_eq!(working.state.borrow().fifo.iter().copied().collect::<Vec<_>>(), [0, 1024]);
    drop(target);drop(first);drop(first_view);
    assert_eq!(working.views.get(), 0);working.finish().unwrap();
    assert_eq!(working.memory.borrow().writes, [(512 + 24, 8), (8, 8)]);
    assert_eq!(&working.memory.borrow().bytes[8..16], &[17; 8]);
    assert!(working.state.borrow().dirty.is_empty());
    working.discard();
}

pub fn run() {
    dirty_transitions();
    failed_refill_with_pinned_dirty_neighbor();
    all_pinned_bypass_then_rotated_victim_retry_finish();
    println!("WORKING_SET_NATIVE_DIRTY_PIN_REFILL_FINISH_OK");
}
