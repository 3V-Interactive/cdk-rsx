struct Facts { retirement_before_flush: bool, writes: usize }

fn clean_completion(scalar:u8, ordinary_error:bool) -> Facts {
    SNAPSHOT_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let result = scope::execute_write(&store, |s| {
        s.cx.records.reserve_one();
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        s.cx.records.publish_row(block, Row { scalar, edge: 0 })?;
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "ordinary clean callback result survives full finalization");
    assert!(SNAPSHOT_DROPS.get() == 1, "clean singleton Store finish naturally destroys one snapshot");
    assert!(DROP_IN_STORE.get(), "Store Active covers clean snapshot destruction");
    scope::assert_quiescent();
    drop(store);
    drop(directory);
    kani::cover!(scalar == 255 && ordinary_error, "maximum clean singleton reaches complete actual Store finish");
    Facts { retirement_before_flush:false, writes:0 }
}

fn dirty_completion(scalar:u8, ordinary_error:bool) -> Facts {
    SNAPSHOT_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    image.write(block, 0, &[0,0]).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(neighbor, 0, &[0x45,0x67]).unwrap();
    image.frame_begin(true).unwrap();
    let result = scope::execute_write_in(&store, &mut image, |s| {
        s.cx.records.reserve_one();
        let row = s.cx.records.publish_row(block, Row { scalar, edge: 0 })?;
        row.dirty.set(true);
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    image.frame_finish().unwrap();
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "ordinary Store callback result survives complete dirty finish");
    assert!(image.bytes[0] == [scalar,0] && image.bytes[1] == [0x45,0x67], "complete dirty finish writes its row and frames its neighbor");
    assert!(SNAPSHOT_DROPS.get() == 1 && image.snapshots_before_finish == 1 && image.store_gone_at_finish && image.provider_gone_at_finish && image.finishes == 1 && image.writes == 3, "complete dirty Store finish drops and flushes once before provider completion");
    assert!(DROP_IN_STORE.get() && !DROP_IN_PROVIDER.get(), "actual Store TLS covers destruction under the supplied exclusive provider seam");
    let facts = Facts { retirement_before_flush:image.retirement_before_flush, writes:image.writes };
    scope::assert_quiescent();
    drop(store); drop(directory); drop(image);
    kani::cover!(scalar == 255 && ordinary_error, "maximum dirty row reaches ordinary Err through complete Store finish");
    facts
}

fn pending_completion(scalar:u8, ordinary_error:bool) -> Facts {
    SNAPSHOT_DROPS.set(0);
    NATIVE_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let exterior = Box::new(73u64);
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    image.write(block, 0, &[0,0]).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(neighbor, 0, &[0x45,0x67]).unwrap();
    let mut orphan = None;
    let result = scope::execute_write_in(&store, &mut image, |s| {
        let forgotten = s.create(&NATIVE_KEY, NativeData { payload: Box::new(scalar) })?;
        orphan = Some(forgotten.reference());
        drop(forgotten);
        s.cx.records.reserve_one();
        let row = s.cx.records.publish_row(block, Row { scalar, edge: 0 })?;
        row.dirty.set(true);
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "ordinary Err still completes the pending and dirty finalizer");
    assert!(NATIVE_DROPS.get() == 1 && NATIVE_SCALAR.get() == scalar && NATIVE_IN_STORE.get(), "actual pending release destroys its typed Box owner once inside Store Active");
    assert!(matches!(store.slot(orphan.unwrap().identity),Err(Error::Stale)), "actual pending release removes the old directory binding");
    assert!(image.retirement_before_flush && image.bytes[0] == [scalar,0] && image.writes == 3, "actual pending retirement precedes exact one dirty writeback");
    assert!(SNAPSHOT_DROPS.get() == 1 && DROP_IN_STORE.get(), "actual complete record finalizer naturally drops one snapshot before Active ends");
    assert!(*exterior == 73 && image.bytes[1] == [0x45,0x67], "complete finalization frames its independent real native owner and stable bytes");
    let facts = Facts { retirement_before_flush:image.retirement_before_flush, writes:image.writes };
    scope::assert_quiescent();
    drop(exterior); drop(store); drop(directory); drop(image);
    kani::cover!(scalar == 255 && ordinary_error, "pending retirement plus dirty finish with ordinary Err is reachable");
    facts
}


fn reuse_completion(scalar:u8, ordinary_error:bool) -> Facts {
    SNAPSHOT_DROPS.set(0);
    NATIVE_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let mut image = Image::new();
    let old = image.allocate(2).unwrap();
    image.write(old,0,&[17,0]).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(neighbor,0,&[0x45,0x67]).unwrap();
    let mut replacement = None;
    let result = scope::execute_write_io(&store,&mut image,|s,storage| {
        s.cx.records.reserve_one();
        let cached = s.cx.records.publish_row(old,Row {scalar:17,edge:0})?;
        cached.dirty.set(true);
        let mut moved = s.cx.records.take_row(old)?.unwrap();
        storage.deallocate(old).unwrap();
        let next = storage.allocate(2).unwrap();
        replacement = Some(next);
        moved.scalar = scalar;
        let target = s.cx.records.publish_row(next,moved)?;
        target.dirty.set(true);
        if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
    });
    let next = replacement.unwrap();
    assert!(result == if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }, "ordinary Err preserves completion after actual cache take and physical-slot reuse");
    assert!(next.offset()==old.offset() && next.generation()!=old.generation() && image.len(old).is_err(), "the checked provider reuses its released slot with a new generation");
    assert!(image.bytes[0]==[scalar,0] && image.bytes[1]==[0x45,0x67] && image.writes==3, "full finalizer writes only the new cached generation and frames its neighbor");
    assert!(image.retired==[1,0,0,0] && image.live==[true,true,false,false], "cache take and complete finish retire only the released record allocation");
    assert!(SNAPSHOT_DROPS.get()==1 && DROP_IN_STORE.get(), "actual cache take moves the Row and complete finish naturally destroys only its current snapshot");
    scope::assert_quiescent();
    let facts = Facts {retirement_before_flush:false,writes:image.writes};
    drop(store);drop(directory);drop(image);
    kani::cover!(scalar==255 && ordinary_error, "actual take plus new generation reuse reaches complete ordinary Err finalization");
    facts
}
