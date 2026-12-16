fn mixed_completion(scalar: u8, stamp: u8, ordinary_error: bool) -> [u8; 2] {
    SNAPSHOT_DROPS.set(0);
    STAMP_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let mut image = Image::new();
    let first = image.allocate(2).unwrap();
    let second = image.allocate(2).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(first, 0, &[!scalar, 0]).unwrap();
    image.write(second, 0, &[0x55, !stamp]).unwrap();
    image.write(neighbor, 0, &[0x45, 0x67]).unwrap();
    image.frame_begin(true).unwrap();
    let result = scope::execute_write_in(&store, &mut image, |s| {
        let records = &s.cx.records;
        records.entries.borrow_mut().reserve_exact(2);
        let left = records.publish_row(first, Row { scalar: !scalar, edge: 0 })?;
        let right = records.publish_stamp(second, Stamp(!stamp))?;
        left.value.borrow_mut().scalar = scalar;
        right.value.borrow_mut().0 = stamp;
        left.dirty.set(true);
        right.dirty.set(true);
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    image.frame_finish().unwrap();
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) },
        "mixed finalization preserves the ordinary callback result");
    // Both expected bytes differ from their initial complements. Two writes
    // in total therefore require exactly one write to each of the two slots.
    assert!(image.bytes[0] == [scalar, 0] && image.bytes[1] == [0x55, stamp] && image.writes == 5,
        "mixed finalization writes each dirty value once through its own codec");
    assert!(image.bytes[2] == [0x45, 0x67] && image.live == [true, true, true, false] && image.retired == [0; 4],
        "mixed finalization preserves the exterior slot and allocation partition");
    assert!(SNAPSHOT_DROPS.get() == 1 && DROP_IN_STORE.get() && STAMP_DROPS.get() == 1 && STAMP_IN_STORE.get(),
        "both mixed boxed snapshots drop exactly once inside Store Active");
    assert!(image.finishes == 1 && image.store_gone_at_finish && image.provider_gone_at_finish,
        "the supplied storage finishes after mixed Store cleanup");
    let after = image.bytes[1];
    scope::assert_quiescent();
    drop(store);
    drop(directory);
    drop(image);
    kani::cover!(!ordinary_error && scalar == 0 && stamp == 255, "mixed writes reach normal success");
    kani::cover!(ordinary_error && scalar == 255 && stamp == 0, "mixed writes reach ordinary Err");
    after
}

#[kani::proof]
#[kani::unwind(4)]
fn actual_mixed_context_flushes_each_snapshot() {
    mixed_completion(kani::any(), kani::any(), kani::any());
}

#[kani::proof]
#[kani::unwind(4)]
fn negative_mixed_context_omits_second_write() {
    let stamp = kani::any();
    let after = mixed_completion(kani::any(), stamp, kani::any());
    assert!(after == [0x55, !stamp], "NEGATIVE_CONTROL_STORE_FINALIZATION_SECOND_UNCHANGED");
}
