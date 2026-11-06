fn cache_growth(value: u8) -> (usize, usize) {
    let (directory, store) = backend::fixture_store(31);
    let cx = ManuallyDrop::new(scope::Context::fixture_new(&store));
    let mut image = Image::new();
    let addresses = cdk_rsx_engine_hylix::using(&mut image, || Ok(cx.fixture_frame(|access| {
        let first = ManuallyDrop::new(Record::new(Row { scalar: value, edge: 0 })?);
        let neighbor = ManuallyDrop::new(Record::new(Row { scalar: 73, edge: 0 })?);
        // These actual unique descriptors remain live through every cached
        // reference; the actual Store loan accompanies the supplied module pin.
        let pin = scope::loan(access);
        cx.records.fixture_reserve_one();
        let first_buffer = cx.records.get::<Row>(first.block)?;
        let before = (first_buffer as *const Buffered<Row>).addr();
        let held_value = first_buffer.value.borrow();
        let other = cx.records.get::<Row>(neighbor.block)?;
        assert!(held_value.scalar == value && other.value.borrow().scalar == 73,
            "real boxed decoded values survive table growth");
        assert!(cx.records.fixture_shape().0 == 2 && cx.records.fixture_shape().1 > 1,
            "actual frame-entry Vec grows while first boxed value is pinned");
        let refused = cx.records.take::<Row>(first.block);
        assert!(matches!(refused, Err(Error::Borrowed)), "actual take refuses an outstanding cached value borrow");
        assert!(cx.records.fixture_shape().0 == 2, "borrow refusal removes no cache entry");
        let after = (cx.records.get::<Row>(first.block)? as *const Buffered<Row>).addr();
        drop(held_value);
        drop(pin);
        Ok((before, after))
    }))).unwrap().unwrap();
    assert!(cx.records.fixture_shape() == (0, 0), "actual Context finish empties and releases decoded table");
    assert!(image.bytes[0] == [value, 0] && image.bytes[1] == [73, 0], "clean snapshots never change stable bytes");
    assert!(image.reads.get() == 2 && image.writes == 2 && image.finishes == 1,
        "cache hit decodes no extra record and clean finish writes no snapshot");
    drop(store);
    drop(directory);
    scope::assert_quiescent();
    addresses
}

// Decode/record liveness are supplied at this smaller handoff. The cache table,
// Box allocations, publication tail, lookup, take and cleanup are actual code.
fn seeded_cache_growth(value: u8) -> (usize, usize) {
    let first = cdk_rsx_engine_hylix::fixture_block(1, 1);
    let neighbor = cdk_rsx_engine_hylix::fixture_block(2, 1);
    let records = FrameRecords::default();
    records.fixture_reserve_one();
    let first_buffer = records.selected_publish_decoded(first, Row { scalar: value, edge: 0 }).unwrap();
    let before = (first_buffer as *const Buffered<Row>).addr();
    let held = first_buffer.value.borrow();
    records.selected_publish_decoded(neighbor, Row { scalar: 73, edge: 0 }).unwrap();
    let current = records.get::<Row>(first).unwrap();
    let after = (current as *const Buffered<Row>).addr();
    assert!(held.scalar == value && current.value.borrow().scalar == value,
        "real cached row survives publication and actual lookup");
    assert!(records.fixture_shape().0 == 2 && records.fixture_shape().1 > 1,
        "actual publication tail grows the real entry Vec");
    assert!(matches!(records.take::<Row>(first), Err(Error::Borrowed)) && records.fixture_shape().0 == 2,
        "actual take refuses a borrowed value without removing entries");
    drop(held);
    let moved = records.take::<Row>(first).unwrap().unwrap();
    assert!(moved.scalar == value && moved.edge == 0 && records.fixture_shape().0 == 1,
        "actual take moves the exact row and removes one entry");
    assert!(records.get::<Row>(neighbor).unwrap().value.borrow().scalar == 73,
        "actual take preserves the unrelated neighbor");
    records.finish().unwrap();
    assert!(records.fixture_shape() == (0, 0), "actual clean finish releases all decoded entries");
    (before, after)
}


// Actual get's cache-hit prefix; only its miss continuation is omitted. Rows
// are decoded, keys distinct and their real unique record owners are pinned.
fn publication_growth(value: u8) -> (usize, usize) {
    let first = cdk_rsx_engine_hylix::fixture_block(1, 1);
    let neighbor = cdk_rsx_engine_hylix::fixture_block(2, 1);
    let records = FrameRecords::default();
    records.fixture_reserve_one();
    let first_buffer = records.selected_publish_decoded(first, Row { scalar: value, edge: 0 }).unwrap();
    let before = (first_buffer as *const Buffered<Row>).addr();
    let held = first_buffer.value.borrow();
    records.selected_publish_decoded(neighbor, Row { scalar: 73, edge: 0 }).unwrap();
    let current = records.selected_cached::<Row>(first).unwrap().unwrap();
    let after = (current as *const Buffered<Row>).addr();
    assert!(held.scalar == value && current.value.borrow().scalar == value,
        "actual hit prefix preserves the pinned decoded row");
    assert!(records.fixture_shape().0 == 2 && records.fixture_shape().1 > 1,
        "actual publication tail grows the owning entry Vec");
    assert!(records.selected_cached::<Row>(neighbor).unwrap().unwrap().value.borrow().scalar == 73,
        "actual hit prefix preserves the unrelated neighbor");
    drop(held);
    (before, after)
}

fn take_row(value: u8) {
    let first = cdk_rsx_engine_hylix::fixture_block(1, 1);
    let neighbor = cdk_rsx_engine_hylix::fixture_block(2, 1);
    let records = FrameRecords::default();
    records.selected_publish_decoded(first, Row { scalar: value, edge: 0 }).unwrap();
    records.selected_publish_decoded(neighbor, Row { scalar: 73, edge: 0 }).unwrap();
    let held = records.selected_cached::<Row>(first).unwrap().unwrap().value.borrow();
    assert!(matches!(records.take::<Row>(first), Err(Error::Borrowed)) && records.fixture_shape().0 == 2,
        "actual take refuses a borrowed row before entry removal");
    drop(held);
    let moved = records.take::<Row>(first).unwrap().unwrap();
    assert!(moved.scalar == value && moved.edge == 0 && records.fixture_shape().0 == 1,
        "actual take moves the exact owned row and removes one entry");
    assert!(records.selected_cached::<Row>(first).unwrap().is_none(),
        "actual taken row is absent before its allocation may be reused");
    assert!(records.selected_cached::<Row>(neighbor).unwrap().unwrap().value.borrow().scalar == 73,
        "actual removal preserves the neighbor entry");
}

fn clean_finish(value: u8) {
    let first = cdk_rsx_engine_hylix::fixture_block(1, 1);
    let records = FrameRecords::default();
    records.selected_publish_decoded(first, Row { scalar: value, edge: 0 }).unwrap();
    records.finish().unwrap();
    assert!(records.fixture_shape() == (0, 0),
        "actual clean finish drops the owning entry Vec outside its loan");
    assert!(records.selected_cached::<Row>(first).unwrap().is_none(),
        "actual clean finish leaves no cached snapshot");
}

fn flush_row(scalar:u8,dirty:bool)->bool {
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(block, 0, &[17, 0]).unwrap();
    image.write(neighbor, 0, &[73, 0]).unwrap();
    let buffered = Buffered { value: RefCell::new(Row { scalar, edge: 0 }), dirty: Cell::new(dirty) };
    buffered.selected_flush_in(block, &mut image).unwrap();
    assert!(!buffered.dirty.get(), "actual successful flush clears the dirty flag");
    assert!(image.bytes[0] == [if dirty { scalar } else { 17 }, 0], "actual flush publishes precisely the dirty row");
    assert!(image.bytes[1] == [73, 0] && image.writes == if dirty { 3 } else { 2 }, "actual flush preserves neighbor and clean rows cause no write");
    buffered.selected_flush_in(block, &mut image).unwrap();
    assert!(image.writes == if dirty { 3 } else { 2 }, "actual completed flush does not write back twice");
    buffered.dirty.get()
}

fn transfer_row(scalar:u8)->u8 {
    let (directory, store) = backend::fixture_store(31);
    let cx = ManuallyDrop::new(scope::Context::fixture_new(&store));
    let mut image = Image::new();
    let edge = image.allocate(2).unwrap();
    let block = image.allocate(2).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(edge, 0, &[29, 0]).unwrap();
    image.write(block, 0, &[17, 1]).unwrap();
    image.write(neighbor, 0, &[73, 0]).unwrap();
    // One typed descriptor owns the initialized codec bytes; no other Record
    // exists for this Block. Its decoded snapshot has the current dirty edit.
    let record = Record::<Row> { block, marker: PhantomData };
    let value = cx.fixture_active(|| {
        let buffered = cx.records.selected_publish_decoded(block, Row { scalar, edge: 1 })?;
        buffered.dirty.set(true);
        let value = record.selected_into_value_in(&mut image)?;
        assert!(cx.records.selected_cached::<Row>(block)?.is_none(), "actual transfer removes old snapshot before deallocation reuse");
        Ok(value)
    }).unwrap();
    assert!(value.scalar == scalar && value.edge == 1, "actual into-value callback moves the edited row with its nested owner");
    assert!(image.live == [true, false, true, false] && image.retired == [0, 1, 0, 0], "transfer frees only its record allocation and keeps nested owner live");
    let reused = image.allocate(2).unwrap();
    image.write(reused, 0, &[91, 0]).unwrap();
    cx.records.selected_post_flush_cleanup().unwrap();
    assert!(reused.offset() == block.offset() && reused.generation() != block.generation(), "record address reuse has a fresh checked generation");
    assert!(image.bytes[1] == [91, 0] && image.bytes[2] == [73, 0], "record reuse and post-flush cleanup preserve fresh bytes and neighbor");
    value.retire(&mut image).unwrap();
    assert!(image.retired == [1, 1, 0, 0], "moved nested owner remains available for one explicit retirement");
    drop(store); drop(directory); scope::assert_quiescent();
    image.retired[1]
}
