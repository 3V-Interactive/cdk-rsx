#[kani::proof]
#[kani::unwind(16)]
fn actual_boxed_cache_survives_growth_and_loan_refusal() {
    let value: u8 = kani::any();
    let (before, after) = cache_growth(value);
    assert!(before == after, "actual cached pointee address stays stable across Vec growth");
    kani::cover!(value == 255 && before == after, "maximum-value cache growth is reachable");
}

#[kani::proof]
#[kani::unwind(16)]
fn actual_buffered_any_roundtrip_preserves_row() {
    let scalar: u8 = kani::any();
    let owner = Box::new(Buffered { value: RefCell::new(Row { scalar, edge: 0 }), dirty: Cell::new(false) });
    let address = (&*owner as *const Buffered<Row>).addr();
    let erased: Box<dyn BufferedValue> = owner;
    let borrowed = erased.as_any().downcast_ref::<Buffered<Row>>().unwrap();
    assert!((borrowed as *const Buffered<Row>).addr() == address, "actual Any projection preserves boxed allocation address");
    let guard = borrowed.value.borrow();
    assert!(!erased.unborrowed() && guard.scalar == scalar, "actual BufferedValue observes live typed borrow");
    drop(guard);
    assert!(erased.unborrowed(), "actual BufferedValue observes completed borrow");
    let restored = erased.into_any().downcast::<Buffered<Row>>().unwrap();
    assert!((&*restored as *const Buffered<Row>).addr() == address, "actual Any owner downcast preserves exact Box");
    let value = restored.value.into_inner();
    assert!(value.scalar == scalar && value.edge == 0, "typed value moves out without alteration");
    kani::cover!(scalar == 255, "maximum-value Any ownership roundtrip is reachable");
}

#[kani::proof]
#[kani::unwind(16)]
fn actual_seeded_cache_growth_take_and_finish() {
    let value: u8 = kani::any();
    let (before, after) = seeded_cache_growth(value);
    assert!(before == after, "actual cached address stays stable across publication growth");
    kani::cover!(value == 255 && before == after, "maximum-value seeded cache lifecycle is reachable");
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_publication_and_cached_lookup_survive_growth() {
    let scalar: u8 = kani::any();
    let (before, after) = publication_growth(scalar);
    assert!(before == after, "actual published Box address survives entry Vec growth");
    kani::cover!(scalar == 255 && before == after, "publication and hit reach the maximum row");
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_take_moves_exact_owner_and_preserves_neighbor() {
    let scalar: u8 = kani::any();
    take_row(scalar);
    kani::cover!(scalar == 255, "take moves the maximum-valued row");
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_clean_finish_drops_snapshots_without_writeback() {
    let scalar: u8 = kani::any();
    clean_finish(scalar);
    kani::cover!(scalar == 255, "clean finish handles the maximum-valued row");
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_post_flush_cleanup_releases_owned_snapshots() {
    let scalar: u8 = kani::any();
    let first = cdk_rsx_engine_hylix::fixture_block(1, 1);
    let records = FrameRecords::default();
    records.selected_publish_decoded(first, Row { scalar, edge: 0 }).unwrap();
    // The earlier flush loop is a supplied successful boundary; its cleanup
    // tail still owns and drops the actual Box<dyn BufferedValue> and Vec.
    records.selected_post_flush_cleanup().unwrap();
    assert!(records.fixture_shape() == (0, 0), "actual post-flush cleanup releases the table allocation");
    assert!(records.selected_cached::<Row>(first).unwrap().is_none(), "actual cleanup leaves no old snapshot");
    kani::cover!(scalar == 255, "post-flush cleanup reaches the maximum row");
}

#[kani::proof]
#[kani::unwind(5)]
fn actual_buffered_flush_publishes_exact_row() {
    let scalar: u8 = kani::any();
    let dirty: bool = kani::any();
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
    kani::cover!(dirty && scalar == 255, "dirty maximum row is published");
    kani::cover!(!dirty, "clean row reaches the no-write branch");
}

#[kani::proof]
#[kani::unwind(5)]
fn actual_record_transfer_removes_old_cache_before_reuse() {
    let scalar: u8 = kani::any();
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
    assert!(image.bytes[1] == [91, 0] && image.bytes[2] == [73, 0], "removed dirty snapshot cannot overwrite reused record or neighbor");
    value.retire(&mut image).unwrap();
    assert!(image.retired == [1, 1, 0, 0], "moved nested owner remains available for one explicit retirement");
    drop(store); drop(directory); scope::assert_quiescent();
    kani::cover!(scalar == 255, "maximum dirty row moves through actual Context cache transfer");
}

#[kani::proof]
#[kani::unwind(5)]
fn actual_record_retirement_releases_nested_owner_once() {
    let scalar: u8 = kani::any();
    let (directory, store) = backend::fixture_store(31);
    let cx = ManuallyDrop::new(scope::Context::fixture_new(&store));
    let mut image = Image::new();
    let edge = image.allocate(2).unwrap();
    let block = image.allocate(2).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(edge, 0, &[29, 0]).unwrap();
    image.write(block, 0, &[17, 1]).unwrap();
    image.write(neighbor, 0, &[73, 0]).unwrap();
    let mut record = ManuallyDrop::new(Record::<Row> { block, marker: PhantomData });
    cx.fixture_active(|| {
        cx.records.selected_publish_decoded(block, Row { scalar, edge: 1 })?;
        record.selected_retire_in(&mut image);
        assert!(cx.records.selected_cached::<Row>(block)?.is_none(), "actual retirement removes decoded row before freeing its bytes");
        Ok(())
    }).unwrap();
    assert!(image.live == [false, false, true, false] && image.retired == [1, 1, 0, 0], "actual retirement callback destroys nested owner and record exactly once");
    assert!(image.bytes[2] == [73, 0] && image.reads.get() == 0, "cached retirement reads no stale bytes and preserves neighbor");
    drop(store); drop(directory); scope::assert_quiescent();
    kani::cover!(scalar == 255, "maximum row reaches cached nested-owner retirement");
}
