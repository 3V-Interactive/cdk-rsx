fn complete_dirty_frame(scalar: u8, ordinary_error: bool) -> u8 {
    SNAPSHOT_DROPS.set(0);
    DROP_IN_STORE.set(false);
    DROP_IN_PROVIDER.set(false);
    let (directory, store) = backend::fixture_store(31);
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    image.write(block, 0, &[0, 0]).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(neighbor, 0, &[0x45, 0x67]).unwrap();
    let events = image.events.clone();
    let result = cdk_rsx_engine_hylix::using(&mut image, || {
        scope::execute_write(&store, |s| {
            s.cx.records.reserve_one();
            let row = s.cx.records.publish_row(block, Row { scalar, edge: 0 })?;
            row.dirty.set(true);
            if ordinary_error { Err(Error::WrongOwner) } else { Ok(()) }
        }).map_err(|_| EngineError::InvalidInput("ordinary callback result"))
    });
    assert!(result == if ordinary_error { Err(EngineError::InvalidInput("ordinary callback result")) } else { Ok(()) }, "ordinary callback result survives complete Store and provider finalization");
    assert!(image.bytes[0] == [scalar, 0] && image.bytes[1] == [0x45, 0x67], "complete actual flush publishes the dirty row and frames its neighbor");
    assert!(image.writes == 3 && image.finishes == 1, "one dirty row is written exactly once before one provider finish");
    assert!(SNAPSHOT_DROPS.get() == 1 && image.snapshots_before_finish == 1, "one owned snapshot naturally drops before provider publication completes");
    assert!(DROP_IN_STORE.get() && DROP_IN_PROVIDER.get(), "snapshot cleanup occurs inside both actual active frames");
    assert!(image.store_gone_at_finish && image.provider_gone_at_finish, "both active frames end before provider completion");
    assert!(events.begins.get() == 1 && events.discards.get() == 0, "successful finalization disarms actual WorkingFrame discard even on ordinary Err");
    scope::assert_quiescent();
    drop(store);
    drop(directory);
    drop(image);
    assert!(events.provider_drops.get() == 1, "the sole provider naturally drops once after complete finalization");
    scalar
}
#[kani::proof]
#[kani::unwind(4)]
fn actual_homogeneous_dirty_frame_naturally_completes() {
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    complete_dirty_frame(scalar, ordinary_error);
    kani::cover!(scalar == 255 && ordinary_error, "ordinary Err finishes a maximum dirty row through actual TLS and natural cleanup");
    kani::cover!(scalar == 0 && !ordinary_error, "successful complete frame publishes its minimum row");
}

#[kani::proof]
#[kani::unwind(4)]
fn diagnostic_homogeneous_clean_store_only() {
    SNAPSHOT_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let scalar: u8 = kani::any();
    scope::execute_write(&store, |s| {
        s.cx.records.reserve_one();
        let block = cdk_rsx_engine_hylix::fixture_block(1, 1);
        s.cx.records.publish_row(block, Row { scalar, edge: 0 })?;
        Ok(())
    }).unwrap();
    assert!(SNAPSHOT_DROPS.get() == 1, "clean singleton Store finish naturally destroys one snapshot");
    assert!(DROP_IN_STORE.get(), "Store Active covers clean snapshot destruction");
    scope::assert_quiescent();
    drop(store);
    drop(directory);
    kani::cover!(scalar == 255, "maximum clean singleton reaches complete actual Store finish");
}

#[kani::proof]
#[kani::unwind(4)]
fn diagnostic_homogeneous_clean_provider() {
    SNAPSHOT_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let scalar: u8 = kani::any();
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    cdk_rsx_engine_hylix::using(&mut image, || {
        Ok(scope::execute_write(&store, |s| {
            s.cx.records.reserve_one();
            s.cx.records.publish_row(block, Row { scalar, edge: 0 })?;
            Ok(())
        }))
    }).unwrap().unwrap();
    assert!(SNAPSHOT_DROPS.get() == 1 && image.finishes == 1, "clean singleton owns both actual Store and provider completion");
    assert!(DROP_IN_STORE.get() && DROP_IN_PROVIDER.get(), "both TLS frames cover clean destruction");
    scope::assert_quiescent();
    drop(store); drop(directory); drop(image);
    kani::cover!(scalar == 255, "maximum clean provider frame is reachable");
}

#[kani::proof]
#[kani::unwind(4)]
fn diagnostic_threaded_dirty_store() {
    SNAPSHOT_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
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
    assert!(SNAPSHOT_DROPS.get() == 1 && image.finishes == 1 && image.writes == 3, "complete dirty Store finish drops and flushes once before provider completion");
    assert!(DROP_IN_STORE.get() && !DROP_IN_PROVIDER.get(), "actual Store TLS covers destruction under the supplied exclusive provider seam");
    scope::assert_quiescent();
    drop(store); drop(directory); drop(image);
    kani::cover!(scalar == 255 && ordinary_error, "maximum dirty row reaches ordinary Err through complete Store finish");
}


#[kani::proof]
#[kani::unwind(4)]
fn diagnostic_pending_owner_dirty_complete_store() {
    SNAPSHOT_DROPS.set(0);
    NATIVE_DROPS.set(0);
    EXTERIOR_DROPS.set(0);
    let (directory, store) = backend::fixture_store(31);
    let scalar: u8 = kani::any();
    let ordinary_error: bool = kani::any();
    let mut image = Image::new();
    let block = image.allocate(2).unwrap();
    image.write(block, 0, &[0,0]).unwrap();
    let neighbor = image.allocate(2).unwrap();
    image.write(neighbor, 0, &[0x45,0x67]).unwrap();
    let mut exterior = None;
    let mut orphan = None;
    let result = scope::execute_write_in(&store, &mut image, |s| {
        let root = s.create(&NATIVE_KEY, NativeData { payload: Box::new(73), retired: false })?;
        exterior = Some(root.reference());
        s.cx.fixture_make_root(root)?;
        let forgotten = s.create(&NATIVE_KEY, NativeData { payload: Box::new(scalar), retired: true })?;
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
    let exterior = exterior.unwrap();
    assert!(store.root() == exterior.identity && store.slot(exterior.identity).unwrap().state == backend::ROOT && EXTERIOR_DROPS.get() == 0, "complete pending finalization preserves its unrelated installed owner");
    let cell = unsafe { &*std::ptr::with_exposed_provenance::<PhysicalModule<NativeModule>>(exterior.pointer) };
    assert!(*cell.data.borrow().payload == 73 && image.bytes[1] == [0x45,0x67], "unrelated native owner and stable bytes retain their actual values");
    scope::assert_quiescent();
    let old = store.remove(exterior.identity).unwrap();
    unsafe { backend::destroy::<NativeModule>(old.pointer) };
    assert!(EXTERIOR_DROPS.get() == 1 && NATIVE_DROPS.get() == 1, "fixture teardown naturally consumes its remaining native owner exactly once");
    drop(store); drop(directory); drop(image);
    kani::cover!(scalar == 255 && ordinary_error, "pending retirement plus dirty finish with ordinary Err is reachable");
}
