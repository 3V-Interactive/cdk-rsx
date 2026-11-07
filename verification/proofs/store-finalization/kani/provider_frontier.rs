// Experimental, not an accepted proof export. No enlarged budget or disabled check.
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
