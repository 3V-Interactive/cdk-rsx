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
