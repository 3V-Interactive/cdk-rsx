use cdk_rsx_store::{HybridMemory, Store, VecMemory};

#[test]
fn nested_execution_resumes_from_bytes_without_copying_payloads() {
    let mut store = Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
    let workflows = workflow_canister::root::create(&mut store, ()).unwrap();
    workflows
        .update(&mut store, |app| app.admit(40, 20, &vec![7; 24 * 1024]))
        .unwrap();
    workflows
        .update(&mut store, |app| app.admit(41, 3, b"independent execution"))
        .unwrap();
    for _ in 0..5 {
        assert!(
            workflows
                .update(&mut store, |app| app.advance(40))
                .unwrap()
                .is_some()
        );
    }
    let before = workflows.read(&store, |app| app.progress(40)).unwrap();
    assert_eq!((before.completed, before.ready), (5, 15));
    let resource_count = store.stats().unwrap().live_resources;

    let (retained, stable) = store.into_memory().into_parts();
    let mut store = Store::open(HybridMemory::new(
        VecMemory::from_bytes(retained.into_bytes()),
        VecMemory::from_bytes(stable.into_bytes()),
    ))
    .unwrap();
    let workflows = workflow_canister::root::open(&store).unwrap();
    assert_eq!(
        workflows.read(&store, |app| app.progress(40)).unwrap(),
        before
    );
    for _ in 0..15 {
        assert!(
            workflows
                .update(&mut store, |app| app.advance(40))
                .unwrap()
                .is_some()
        );
    }
    assert!(
        workflows
            .update(&mut store, |app| app.advance(40))
            .unwrap()
            .is_none()
    );
    let after = workflows.read(&store, |app| app.progress(40)).unwrap();
    let recent = workflows.read(&store, |app| app.recent(40)).unwrap();
    assert_eq!(
        (after.completed, after.ready, after.history_entries),
        (20, 0, 16)
    );
    assert_eq!(recent.first().unwrap().node, 4);
    let last = recent.last().unwrap();
    assert_eq!(last.node, 19);
    assert_eq!(last.result, 7 * 32 + 19);
    assert_eq!(after.input_bytes, 24 * 1024);
    assert_eq!(store.stats().unwrap().live_resources, resource_count);
    let independent = workflows.read(&store, |app| app.progress(41)).unwrap();
    assert_eq!((independent.completed, independent.ready), (0, 3));
}
